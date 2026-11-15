use std::path::Path;

use markhor_contract::adapter::{AdapterEvent, TurnRequest};
use markhor_contract::context_window::{CompactTrigger, is_compact_command};
use markhor_contract::ids::NativeSessionId;
use serde_json::Value;
use tokio::sync::mpsc;

use super::Channels;
use super::compact_first::compact_before_prompt;
use crate::adapter::Timeouts;
use crate::agent_process::{Applied, ClaudeProcess};
use crate::approval::Approvals;
use crate::drive::{Driver, Fence, Outcome};
use crate::normalize::Normalizer;
use crate::stdin::StdinLink;
use crate::steer_inbox::{SteerInbox, StopInbox};
use crate::task_store::{LIST_ID_ENV, TaskStore};
use crate::wire_control::user_message_line;

/* a fork reports the id we chose */
fn expected_session(request: &TurnRequest) -> &NativeSessionId {
    match request.cut.as_ref().filter(|_| request.resume) {
        Some(cut) => &cut.new_session_id,
        None => &request.native_session_id,
    }
}

/* the prompt uuid is the run id */
pub(super) async fn drive_prompt(
    request: &TurnRequest,
    (content, inbox, stops): (&Value, SteerInbox, StopInbox),
    process: &mut ClaudeProcess,
    events: &mpsc::Sender<AdapterEvent>,
    (channels, timeouts): (Channels, Timeouts),
    warm: bool,
    config_root: Option<&Path>,
) -> (Driver, Outcome) {
    let prompt = request.run_id.to_string();
    let session = expected_session(request);
    let normalizer = Normalizer::new(session).compact_trigger(CompactTrigger::of_command(
        is_compact_command(&request.text),
    ));
    let normalizer = match request.spawn.config_dir.as_deref().or(config_root) {
        Some(root) => {
            let list = std::env::var(LIST_ID_ENV).ok();

            normalizer.with_task_store(TaskStore::new(root, list.as_deref(), &session.0))
        }
        None => normalizer,
    };
    let stdin = std::mem::replace(&mut process.stdin, StdinLink::closed());
    let mut driver = Driver::new(
        stdin,
        normalizer,
        events.clone(),
        channels,
        timeouts,
        format!("markhor-interrupt-{}", request.run_id),
        Approvals::new(process.guard.clone()),
    );

    driver.warm = warm;
    driver.steering.inbox = inbox;
    driver.stops = stops;
    driver.steering.run_id = request.run_id;
    driver.carry = std::mem::take(&mut process.carry);
    driver
        .normalizer
        .adopt_subagents(std::mem::take(&mut driver.carry.subagents));

    if driver.carry.mcp.is_none() {
        driver.carry.mcp = request.spawn.mcp.clone();
    }

    if warm && driver.carry.wake_open {
        driver.waiting_wake = true;
        driver.written_known = true;
        driver.fence = Fence::Boundary;

        if let Some(outcome) = driver.replay_held().await {
            return (driver, outcome);
        }

        let settled = driver
            .drive(&mut process.stdout, &mut process.child, &process.group)
            .await;

        if !matches!(settled, Outcome::WakeSettled) {
            return (driver, settled);
        }
    }

    if warm && driver.carry.plan_drifted {
        return (driver, Outcome::ModeDrift);
    }

    if request.spawn.compact_first
        && let Some(outcome) =
            compact_before_prompt(&mut driver, process, request, (&prompt, warm)).await
    {
        return (driver, outcome);
    }

    let after_compact = request.spawn.compact_first;
    let resumed = match warm {
        _ if after_compact => None,
        true => driver.resume(request, &prompt).await,
        false => {
            driver.carry.applied = Applied::of(request);

            None
        }
    };
    let outcome = match resumed {
        Some(outcome) => outcome,
        None => {
            driver.written_known = false;
            driver
                .stdin
                .prompt(user_message_line(content.clone(), &prompt));
            driver
                .drive(&mut process.stdout, &mut process.child, &process.group)
                .await
        }
    };

    (driver, outcome)
}
