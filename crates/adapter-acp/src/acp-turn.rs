use std::time::Duration;

use serde_json::json;
use tokio::sync::mpsc;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use zenro_contract::ids::NativeSessionId;
use zenro_contract::stderr_tail::{StderrTail, drain_stderr, exit_text};

use crate::acp_auth::sign_in_message;
use crate::acp_call::await_response;
use crate::acp_content::prompt_blocks;
use crate::acp_end::TurnEnd;
use crate::acp_init::{AgentCaps, initialize_params, parse_init};
use crate::acp_io::Conn;
use crate::acp_launch::Pipes;
use crate::acp_mode::apply_mode;
use crate::acp_model::apply_model;
use crate::acp_process::{Cleanup, ProcessGroup};
use crate::acp_prompt::{Channels, Prompt, PromptResult};
use crate::acp_session::{OpenError, describe, open_session};
use crate::acp_spec::AcpAgentSpec;
use crate::acp_timeouts::Timeouts;

/* detached children may hold stderr open */
const DRAIN_BOUND: Duration = Duration::from_millis(200);

pub struct TurnSetup {
    pub spec: AcpAgentSpec,
    pub request: TurnRequest,
    pub group: ProcessGroup,
    pub pipes: Pipes,
    pub events: mpsc::Sender<AdapterEvent>,
    pub channels: Channels,
    pub timeouts: Timeouts,
}

pub async fn run_turn(setup: TurnSetup) {
    let TurnSetup {
        spec,
        request,
        mut group,
        pipes,
        events,
        mut channels,
        timeouts,
    } = setup;
    let tail = StderrTail::default();
    let drain = tokio::spawn(drain_stderr(pipes.stderr, tail.clone(), "acp"));
    let mut conn = Conn::attach(pipes.stdin, pipes.stdout);
    let end = drive(&mut conn, &spec, &request, &events, &mut channels, timeouts).await;
    let graceful = end
        .as_ref()
        .is_some_and(|end| end.status == TurnEndStatus::Completed);
    let died = !group.alive();

    /* stdin EOF lets the agent save */
    drop(conn);

    let grace = if graceful {
        timeouts.exit_grace
    } else {
        Duration::ZERO
    };
    let cleanup = group.stop(grace, timeouts.kill_grace).await;

    if tokio::time::timeout(DRAIN_BOUND, drain).await.is_err() {
        tracing::debug!("agent stderr still open after its exit");
    }

    let Some(end) = end else {
        return;
    };
    let end = explain(end, (&tail, &group, died), cleanup);

    for event in end.into_events() {
        if events.send(event).await.is_err() {
            tracing::debug!("turn ended after its receiver closed");

            return;
        }
    }
}

async fn drive(
    conn: &mut Conn,
    spec: &AcpAgentSpec,
    request: &TurnRequest,
    events: &mpsc::Sender<AdapterEvent>,
    channels: &mut Channels,
    timeouts: Timeouts,
) -> Option<TurnEnd> {
    let caps = match handshake(conn, &spec.label, timeouts).await {
        Ok(caps) => caps,
        Err(end) => return Some(end),
    };
    let opened = match open_session(conn, &caps, request, &timeouts).await {
        Ok(opened) => {
            /* a load replays old mode updates; only newer ones count */
            conn.watch.forget_mode();

            opened
        }
        Err(OpenError::Auth) => {
            let text = sign_in_message(&spec.label, &spec.command, &caps.auth_methods);

            return Some(TurnEnd::signed_out(text));
        }
        Err(OpenError::Failed(message)) => return Some(TurnEnd::failed(message)),
    };
    let started = AdapterEvent::SessionStarted {
        native_session_id: NativeSessionId(opened.session_id.clone()),
        model: opened
            .current_model
            .clone()
            .unwrap_or_else(|| "default".to_owned()),
    };

    events.send(started).await.ok()?;

    if let Some(lost) = opened.lost.clone() {
        events.send(AdapterEvent::Notice(lost)).await.ok()?;
    }

    if *channels.interrupt.borrow() {
        return Some(TurnEnd::interrupted());
    }

    if let Err(message) = apply_model(conn, request.model.as_deref(), &opened, &timeouts).await {
        return Some(TurnEnd::failed(message));
    }

    let ceiling = request.controls.permission_mode;
    let held = match apply_mode(conn, (spec, &caps), ceiling, &opened, &timeouts).await {
        Ok(held) => held,
        Err(message) => return Some(TurnEnd::failed(message)),
    };

    let blocks = match prompt_blocks(request, &caps) {
        Ok(blocks) => blocks,
        Err(message) => return Some(TurnEnd::failed(message)),
    };
    let params = json!({ "sessionId": opened.session_id, "prompt": blocks });
    let (prompt_id, mut flushed) = conn.request_tracked("session/prompt", &params);
    let mode = request.controls.permission_mode;
    let session = (opened.session_id.as_str(), spec.label.as_str());
    let mut prompt = Prompt::new(conn, events, channels, session, mode, timeouts).enforcing(held);
    let result = prompt.run(prompt_id).await;

    match result {
        PromptResult::End(end) => Some(end),
        PromptResult::AgentGone => Some(match flushed.try_recv() {
            Ok(false) => TurnEnd::failed("The turn never reached the agent."),
            _ => TurnEnd::unknown(
                "The agent exited mid-turn; Zenro can't tell whether the work finished.",
            ),
        }),
        PromptResult::AdapterShutdown => Some(TurnEnd::new(
            TurnEndStatus::Interrupted,
            Some("adapter shut down".to_owned()),
        )),
        PromptResult::CancelTimedOut => Some(TurnEnd::interrupted()),
        PromptResult::ConsumerGone => None,
    }
}

async fn handshake(conn: &mut Conn, label: &str, timeouts: Timeouts) -> Result<AgentCaps, TurnEnd> {
    let id = conn.request("initialize", &initialize_params());
    let reply = await_response(conn, id, timeouts.initialize, |_, _| {}).await;
    let result = reply.map_err(|error| match error.is_auth_required() {
        true => TurnEnd::signed_out(format!("Sign in to {label}.")),
        false => TurnEnd::failed(describe("initialize", &error)),
    })?;

    parse_init(&result).map_err(TurnEnd::failed)
}

fn explain(
    mut end: TurnEnd,
    (tail, group, died): (&StderrTail, &ProcessGroup, bool),
    cleanup: Cleanup,
) -> TurnEnd {
    if let Cleanup::Unknown(reason) = cleanup {
        end.status = TurnEndStatus::Unknown;
        end.error = Some(match end.error {
            Some(error) => format!("{error}; {reason}"),
            None => reason,
        });
    }

    let broken = matches!(end.status, TurnEndStatus::Failed | TurnEndStatus::Unknown);

    if let (true, true, Some(error)) = (died, broken, end.error.as_deref()) {
        let exit = exit_text(group.exit_status());

        end.error = Some(tail.explain(&format!("{error} ({exit})")));
    }

    end
}
