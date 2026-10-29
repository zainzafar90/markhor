use std::time::Duration;

use serde_json::json;
use tokio::sync::mpsc;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use zenro_contract::stderr_drain::StderrDrain;
use zenro_contract::stderr_tail::StderrTail;

use crate::acp_content::prompt_blocks;
use crate::acp_end::TurnEnd;
use crate::acp_io::Conn;
use crate::acp_launch::Pipes;
use crate::acp_process::ProcessGroup;
use crate::acp_prompt::{Channels, Prompt, PromptResult};
use crate::acp_setup::prepare;
use crate::acp_spec::AcpAgentSpec;
use crate::acp_timeouts::Timeouts;
use crate::acp_turn_explain::explain;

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
    let mut drain = start_stderr(pipes.stderr, tail.clone());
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

    drain.settle(DRAIN_BOUND).await;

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

fn start_stderr<R>(stderr: R, tail: StderrTail) -> StderrDrain
where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
    StderrDrain::start(stderr, tail, "acp")
}

#[cfg(test)]
#[path = "acp-stderr-tests.rs"]
mod stderr_tests;

async fn drive(
    conn: &mut Conn,
    spec: &AcpAgentSpec,
    request: &TurnRequest,
    events: &mpsc::Sender<AdapterEvent>,
    channels: &mut Channels,
    timeouts: Timeouts,
) -> Option<TurnEnd> {
    let (opened, held, caps) = tokio::select! {
        result = prepare(conn, spec, request, events, timeouts) => match result {
            Ok(prepared) => prepared,
            Err(end) => return Some(end),
        },
        Ok(_) = channels.interrupt.wait_for(|stop| *stop) => {
            return Some(TurnEnd::interrupted());
        }
        _ = channels.shutdown.changed() => return Some(TurnEnd::interrupted()),
        _ = events.closed() => return None,
    };

    /* a stop during setup must not be followed by a prompt */
    if *channels.interrupt.borrow() {
        return Some(TurnEnd::interrupted());
    }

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
        PromptResult::CancelTimedOut => Some(TurnEnd::unknown(
            "The agent did not confirm cancel; its work may have run.",
        )),
        PromptResult::ConsumerGone => None,
    }
}
