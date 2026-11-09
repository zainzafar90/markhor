use std::sync::Arc;

use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::warm::Parking;
use serde_json::Value;
use tokio::sync::mpsc;
use tokio::time::timeout;

use crate::adapter::Timeouts;
use crate::drive_state::{Channels, Driver, Outcome};
use crate::ending::{TurnEnd, end_without_result};
use crate::group::ProcessGroup;
use crate::owner::{ProcessOwner, recorded};
use crate::parked_pi::{ParkedPi, Resumed};
use crate::reference::ReferenceGuard;
use crate::stderr_drain::StderrDrain;
use crate::warm_pi::{Agent, LivePi, park};

pub struct TurnSetup {
    pub request: TurnRequest,
    pub images: Vec<Value>,
    pub guard: ReferenceGuard,
    pub agent: Agent,
    pub parking: Arc<Parking<ParkedPi>>,
    pub events: mpsc::Sender<AdapterEvent>,
    pub channels: Channels,
    pub timeouts: Timeouts,
    pub start_owner: Option<ProcessOwner>,
}

pub async fn run_turn(setup: TurnSetup) {
    let TurnSetup {
        request,
        images,
        guard,
        agent,
        parking,
        events,
        channels,
        timeouts,
        start_owner,
    } = setup;

    if let Err(error) = recorded(&agent, &start_owner, request.run_id).await {
        return refuse_start(agent, error, &events, &timeouts).await;
    }

    let (mut live, wake_open) = match agent {
        Agent::Warm(parked) => match parked.resume().await {
            Some(Resumed { live, wake_open }) => (live, wake_open),
            None => {
                send_end(&events, Some(TurnEnd::failed("the warm agent was lost"))).await;

                return;
            }
        },
        Agent::Cold { group, extension } => match LivePi::attach(group, extension) {
            Ok(live) => (live, false),
            Err(failed) => {
                let (mut group, _extension) = *failed;

                group.kill();

                let cleanup = group.stop(&timeouts).await;
                let end = TurnEnd::failed("agent pipes unavailable").after(cleanup);

                send_end(&events, Some(end)).await;

                return;
            }
        },
    };

    let mut driver = Driver::new(
        live.stdin.take(),
        request,
        images,
        events.clone(),
        channels,
        timeouts,
        guard,
    );

    driver.wake_open = wake_open;

    let outcome = driver.drive(&mut live.lines, &live.group).await;

    if parkable(&outcome, &driver, &live.group) && driver.flush().await {
        live.stdin = driver.stdin.take();

        let chat = driver.request.conversation_id;

        return park(&parking, chat, live, &events, timeouts).await;
    }

    driver.stdin.close();

    if !matches!(outcome, Outcome::Stopped(_)) {
        live.group.kill();
    }

    let cleanup = live.group.stop(&timeouts).await;
    let exit = live.group.exit_status();
    let mut stderr = std::mem::replace(&mut live.stderr, StderrDrain::start(None));

    drop(live);

    if !matches!(outcome, Outcome::ConsumerGone) && !driver.flush().await {
        return;
    }

    let end = match outcome {
        Outcome::Stopped(end) => Some(end),
        Outcome::NoResult(reason) => {
            resolve_written(&mut driver, &timeouts).await;

            let exited = reason.is_none();
            let end = end_without_result(driver.facts, reason);

            match exited {
                true => Some(stderr.explain(end, exit).await),
                false => Some(end),
            }
        }
        Outcome::AdapterGone => Some(TurnEnd::new(
            TurnEndStatus::Interrupted,
            Some("adapter shut down".into()),
        )),
        Outcome::ConsumerGone => None,
    };

    send_end(&events, end.map(|end| end.after(cleanup))).await;
}

/* only a clean, idle, live pi waits */
fn parkable(outcome: &Outcome, driver: &Driver, group: &ProcessGroup) -> bool {
    let completed = matches!(
        outcome,
        Outcome::Stopped(end) if end.status == TurnEndStatus::Completed
    );

    driver.request.keep_warm
        && completed
        && !driver.exited
        && !driver.session_switched
        && driver.pending.is_empty()
        && !driver.steers.awaiting_answer()
        && !driver.clear_pending
        && !driver.steers.held_by_pi()
        && group.alive()
}

async fn send_end(events: &mpsc::Sender<AdapterEvent>, end: Option<TurnEnd>) {
    let Some(end) = end else {
        return;
    };

    if let Some(reason) = end.reason_event()
        && events.send(reason).await.is_err()
    {
        return;
    }

    if events.send(end.into_event()).await.is_err() {
        tracing::debug!("turn ended after its receiver closed");
    }
}

async fn resolve_written(driver: &mut Driver, timeouts: &Timeouts) {
    if driver.prompt_ack.is_some() || driver.written_known {
        return;
    }

    let written = timeout(timeouts.kill_grace, &mut driver.prompt_written).await;

    driver.facts.prompt_sent = matches!(written, Ok(Ok(true)));
    driver.written_known = true;
}

async fn refuse_start(
    agent: Agent,
    error: String,
    events: &mpsc::Sender<AdapterEvent>,
    timeouts: &Timeouts,
) {
    if let Agent::Cold { mut group, .. } = agent {
        group.kill();

        let cleanup = group.stop(timeouts).await;

        send_end(events, Some(TurnEnd::failed(error).after(cleanup))).await;
    }
}
