use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use serde_json::json;
use tokio::sync::mpsc;

use crate::acp_caps::Learned;
use crate::acp_content::prompt_blocks;
use crate::acp_end::TurnEnd;
use crate::acp_io::Conn;
use crate::acp_model::refresh_model;
use crate::acp_parked::Session;
use crate::acp_prompt::{Channels, Prompt, PromptResult};
use crate::acp_setup::prepare;
use crate::acp_spec::AcpAgentSpec;
use crate::acp_timeouts::Timeouts;

pub struct Driven {
    pub end: Option<TurnEnd>,
    /* only a clean, completed turn leaves one */
    pub session: Option<Session>,
}

pub async fn drive(
    conn: &mut Conn,
    (spec, request, learned): (&AcpAgentSpec, &TurnRequest, &Learned),
    (events, channels): (&mpsc::Sender<AdapterEvent>, &mut Channels),
    (timeouts, warm): (Timeouts, Option<Session>),
) -> Driven {
    let over = |end| Driven {
        end: Some(end),
        session: None,
    };
    let (mut opened, held, caps) = tokio::select! {
        result = prepare(conn, spec, request, events, (timeouts, warm, learned)) => match result {
            Ok(prepared) => prepared,
            Err(end) => return over(end),
        },
        Ok(_) = channels.interrupt.wait_for(|stop| *stop) => {
            return over(TurnEnd::interrupted());
        }
        _ = channels.shutdown.changed() => return over(TurnEnd::interrupted()),
        _ = events.closed() => return Driven { end: None, session: None },
    };

    /* setup cancellation forbids prompt dispatch */
    if *channels.interrupt.borrow() {
        return over(TurnEnd::interrupted());
    }

    let blocks = match prompt_blocks(request, &caps) {
        Ok(blocks) => blocks,
        Err(message) => return over(TurnEnd::failed(message)),
    };
    let params = json!({ "sessionId": opened.session_id, "prompt": blocks });
    let (prompt_id, mut flushed) = conn.request_tracked("session/prompt", &params);
    let mode = request.controls.permission_mode;
    let session = (opened.session_id.as_str(), spec.label.as_str());
    let mut prompt = Prompt::new(conn, events, channels, session, mode, timeouts).enforcing(held);
    let result = prompt.run(prompt_id).await;
    let idle = prompt.idle();
    let end = match result {
        PromptResult::End(end) => Some(end),
        PromptResult::AgentGone => Some(match flushed.try_recv() {
            Ok(false) => TurnEnd::failed("The turn never reached the agent."),
            _ => TurnEnd::unknown(
                "The agent exited mid-turn; Markhor can't tell whether the work finished.",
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
    };
    let completed = end
        .as_ref()
        .is_some_and(|end| end.status == TurnEndStatus::Completed);

    if completed && idle {
        refresh_model(conn, &mut opened);
    }

    Driven {
        end,
        session: (completed && idle).then_some(Session { opened, caps }),
    }
}
