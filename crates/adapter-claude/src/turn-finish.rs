use std::sync::Arc;

use markhor_contract::adapter::{AdapterEvent, AdapterNotes, TurnEndStatus, TurnRequest};
use markhor_contract::ids::RunId;
use markhor_contract::stderr_tail::exit_text;
use markhor_contract::warm::Parking;
use tokio::sync::mpsc;
use tokio::time::timeout;

use crate::adapter::Timeouts;
use crate::agent_process::{ClaudeProcess, settled_stderr, stop_process};
use crate::drive::{Driver, Outcome};
use crate::ending::{TurnEnd, end_without_result};
use crate::normalize::Stop;
use crate::parked_agent::ParkedClaude;
use crate::parked_observe::WakeReplies;
use crate::stdin::StdinLink;

pub type Parked<'a> = (
    &'a Arc<Parking<ParkedClaude>>,
    &'a mpsc::Sender<AdapterEvent>,
    Timeouts,
    Option<AdapterNotes>,
);

/* park clean ends; otherwise stop and report */
pub async fn finish(
    request: &TurnRequest,
    mut process: ClaudeProcess,
    mut driver: Driver,
    outcome: Outcome,
    (parking, events, timeouts, notes): Parked<'_>,
) {
    driver.grants.settle(timeouts.kill_grace).await;
    process.stdin = std::mem::replace(&mut driver.stdin, StdinLink::closed());
    process.carry = std::mem::take(&mut driver.carry);
    process.carry.model = driver.normalizer.model().map(str::to_owned);

    let replies = WakeReplies {
        conversation_id: request.conversation_id,
        notes,
    };

    if matches!(outcome, Outcome::ModeDrift) && process.carry.busy() {
        let parked = ParkedClaude::park(
            process,
            (request.native_session_id.clone(), credential_of(request)),
            timeouts,
            replies,
        );
        let ended = AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("Claude changed plan mode while background work remains active".into()),
        };

        parking
            .park_and_report(request.conversation_id, parked, events, ended)
            .await;

        return;
    }

    process.carry.wake_open = false;

    /* background work outlives a cold turn */
    let wanted = request.keep_warm || process.carry.background_tasks > 0;
    let parkable = wanted && !driver.plan_switched && driver.steering.settled();

    if parkable && completed_by_agent(&outcome) && process.alive() {
        let parked = ParkedClaude::park(
            process,
            (request.native_session_id.clone(), credential_of(request)),
            timeouts,
            replies,
        );
        let end = AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        };

        parking
            .park_and_report(request.conversation_id, parked, events, end)
            .await;

        return;
    }

    let ClaudeProcess {
        mut child,
        group,
        mut stdin,
        stderr,
        stderr_drain,
        ..
    } = process;

    group.settle_refresh().await;
    stdin.close();

    /* an unread steer must not run later */
    if !matches!(outcome, Outcome::Stopped(Stop::Result(_))) || !driver.steering.settled() {
        group.kill();
    }

    stop_process(&mut child, group, &timeouts).await;

    let end = match outcome {
        Outcome::Stopped(Stop::Result(end) | Stop::Reject(end)) => Some(end),
        Outcome::NoResult(reason) => {
            if !driver.written_known {
                driver.facts.prompt_written = written_in_time(&mut stdin, &timeouts).await;
            }

            let exited = reason
                .is_none()
                .then(|| exit_text(child.try_wait().ok().flatten()));
            let tail = settled_stderr(&stderr, stderr_drain, timeouts.kill_grace).await;
            let mut end = end_without_result(driver.facts, reason);

            if end.status != TurnEndStatus::Interrupted {
                end.error = end.error.map(|error| match &exited {
                    Some(exited) => tail.explain(&format!("{error} ({exited})")),
                    None => tail.explain(&error),
                });
            }

            Some(end)
        }
        Outcome::AdapterGone => Some(TurnEnd::new(
            TurnEndStatus::Interrupted,
            Some("adapter shut down".into()),
        )),
        Outcome::ConsumerGone => None,
        Outcome::WakeSettled | Outcome::ModeDrift => Some(TurnEnd::new(
            TurnEndStatus::Failed,
            Some("Claude mode could not be validated before the prompt".into()),
        )),
    };

    send_end(events, end).await;
}

fn credential_of(request: &TurnRequest) -> Option<RunId> {
    request.spawn.mcp.as_ref().map(|_| request.run_id)
}

fn completed_by_agent(outcome: &Outcome) -> bool {
    matches!(
        outcome,
        Outcome::Stopped(Stop::Result(end)) if end.status == TurnEndStatus::Completed
    )
}

pub async fn send_end(events: &mpsc::Sender<AdapterEvent>, end: Option<TurnEnd>) {
    let Some(end) = end else {
        return;
    };

    for event in end.into_events() {
        if events.send(event).await.is_err() {
            tracing::debug!("turn ended after its receiver closed");

            return;
        }
    }
}

/* proven lost before init; the server restarts it with a brief */
pub async fn report_lost(events: &mpsc::Sender<AdapterEvent>) {
    if events.send(AdapterEvent::ResumeLost).await.is_err() {
        return;
    }

    let lost = TurnEnd::new(
        TurnEndStatus::Failed,
        Some("the agent's session is gone".to_owned()),
    );

    send_end(events, Some(lost)).await;
}

async fn written_in_time(stdin: &mut StdinLink, timeouts: &Timeouts) -> bool {
    let written = timeout(timeouts.kill_grace, &mut stdin.written).await;

    matches!(written, Ok(Ok(true)))
}

pub async fn retire(process: ClaudeProcess, timeouts: &Timeouts) {
    let ClaudeProcess {
        mut child, group, ..
    } = process;

    group.settle_refresh().await;
    group.kill();
    stop_process(&mut child, group, timeouts).await;
}

#[cfg(test)]
#[path = "retirement-refresh-tests.rs"]
mod retirement_refresh_tests;
