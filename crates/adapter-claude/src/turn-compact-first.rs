use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::context_window::{COMPACT_COMMAND, CompactTrigger};
use markhor_contract::run_end::RunNotice;
use serde_json::json;

use crate::agent_process::{Applied, ClaudeProcess};
use crate::drive::{Driver, Fence, Outcome};
use crate::ending::TurnFacts;
use crate::normalize::Stop;
use crate::wire_control::user_message_line;

pub const SENT_AS_IS: &str = "Could not compact; sent as is";

/* ok: the prompt may follow; an outcome ends the run now */
pub async fn compact_before_prompt(
    driver: &mut Driver,
    process: &mut ClaudeProcess,
    request: &TurnRequest,
    (prompt, warm): (&str, bool),
) -> Option<Outcome> {
    let id = format!("{prompt}-compact");

    let resumed = match warm {
        true => driver.resume(request, &id).await,
        false => {
            driver.carry.applied = Applied::of(request);

            None
        }
    };

    if resumed.is_some() {
        return resumed;
    }

    driver.normalizer.set_compact_trigger(CompactTrigger::Idle);
    driver.written_known = false;
    driver
        .stdin
        .prompt(user_message_line(json!(COMPACT_COMMAND), &id));

    let outcome = driver
        .drive(&mut process.stdout, &mut process.child, &process.group)
        .await;

    driver.normalizer.set_compact_trigger(CompactTrigger::Auto);

    match outcome {
        Outcome::Stopped(Stop::Result(end)) if !driver.facts.interrupted => {
            if end.status == TurnEndStatus::Failed && !notice_sent(driver, &end).await {
                return Some(Outcome::ConsumerGone);
            }

            driver.facts = TurnFacts::default();
            driver.fence = Fence::Open;
            driver.written_known = false;

            None
        }
        other => Some(other),
    }
}

async fn notice_sent(driver: &Driver, end: &crate::ending::TurnEnd) -> bool {
    tracing::warn!(error = ?end.error, "idle compaction failed; sending as is");

    driver
        .events
        .send(AdapterEvent::Notice(RunNotice::compaction_failed(
            SENT_AS_IS,
        )))
        .await
        .is_ok()
}
