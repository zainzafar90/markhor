use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::{
    AdapterEvent, ApprovalDecision, QuestionAnswer, SteerInput, TurnEndStatus, TurnRequest,
};
use markhor_contract::warm::Parking;
use tokio::process::Child;
use tokio::sync::{mpsc, watch};
use tokio::time::timeout;

use crate::adapter::Timeouts;
use crate::codex_live::{Agent, LiveCodex, attach, parkable};
use crate::codex_parked::ParkedCodex;
use crate::drive::{Driver, Outcome, Stop};
use crate::ending::{TurnEnd, end_without_result, explained, send_end};
use crate::group::ProcessGroup;
use crate::reference::ReferenceGuard;
use crate::session::Session;

const EXIT_SETTLE: Duration = Duration::from_millis(300);

pub struct TurnSetup {
    pub request: TurnRequest,
    pub guard: ReferenceGuard,
    pub agent: Agent,
    pub parking: Arc<Parking<ParkedCodex>>,
    pub events: mpsc::Sender<AdapterEvent>,
    pub interrupt: watch::Receiver<bool>,
    pub decisions: mpsc::Receiver<ApprovalDecision>,
    pub answers: mpsc::Receiver<QuestionAnswer>,
    pub steers: mpsc::Receiver<SteerInput>,
    pub shutdown: watch::Receiver<()>,
    pub timeouts: Timeouts,
}

pub async fn run_turn(setup: TurnSetup) {
    let TurnSetup {
        request,
        guard,
        agent,
        parking,
        events,
        interrupt,
        decisions,
        answers,
        steers,
        shutdown,
        timeouts,
    } = setup;

    let (live, thread, held) = match agent {
        Agent::Parked(parked) => {
            let thread = parked.thread.clone();

            match parked.resume().await {
                Some(resumed) => (resumed.live, Some(thread), resumed.held),
                None => {
                    send_end(&events, Some(TurnEnd::failed("the warm agent was lost"))).await;

                    return;
                }
            }
        }
        Agent::Spawned(child, group) => match attach(child, group, &timeouts).await {
            Some(live) => (live, None, Vec::new()),
            None => {
                send_end(&events, Some(TurnEnd::failed("agent pipes unavailable"))).await;

                return;
            }
        },
    };

    let LiveCodex {
        mut child,
        group,
        stdin,
        mut lines,
        stderr,
        drain,
    } = live;
    let (keep_warm, chat) = (request.keep_warm, request.conversation_id);
    let session = match thread {
        Some(thread) => Session::warm(request, thread),
        None => Session::new(request),
    };

    let mut driver = Driver::new(
        stdin,
        session,
        events.clone(),
        (interrupt, shutdown, decisions, answers),
        steers,
        timeouts,
        guard,
    );

    driver.parked_lines = held;

    let outcome = driver.drive(&mut lines, &mut child, &group).await;

    driver.grants.settle(timeouts.kill_grace).await;

    let warm = keep_warm
        .then(|| parkable(&outcome, &driver, &mut child))
        .flatten();

    if let (Some(thread), Outcome::Stopped(Stop::Turn(end))) = (warm, &outcome) {
        let live = LiveCodex {
            child,
            group,
            stdin: driver.stdin,
            lines,
            stderr,
            drain,
        };

        let parked = ParkedCodex::park(live, thread, timeouts);

        parking
            .park_and_report(chat, parked, &events, end.clone().into_event())
            .await;

        return;
    }

    driver.stdin.close();

    /* EOF can beat the leader's exit */
    if matches!(outcome, Outcome::NoResult(_)) && !driver.exited {
        driver.exited = timeout(EXIT_SETTLE, child.wait()).await.is_ok();
    }

    if !matches!(outcome, Outcome::Stopped(Stop::Turn(_))) {
        group.kill();
    }

    stop_process(&mut child, group, &timeouts).await;

    let exited = driver
        .exited
        .then(|| child.try_wait().ok().flatten())
        .flatten();
    let end = match outcome {
        Outcome::Stopped(Stop::Turn(end)) => Some(end),
        Outcome::Stopped(Stop::Reject(end)) => Some(explained(end, None, &stderr).await),
        Outcome::Stopped(Stop::Lost) => match events.send(AdapterEvent::ResumeLost).await {
            Ok(()) => Some(TurnEnd::failed("the agent's thread is gone")),
            Err(_) => None,
        },
        Outcome::NoResult(reason) => {
            resolve_written(&mut driver, &timeouts).await;

            let end = end_without_result(driver.facts, reason);

            Some(explained(end, exited, &stderr).await)
        }
        Outcome::AdapterGone => Some(TurnEnd::new(
            TurnEndStatus::Interrupted,
            Some("adapter shut down".into()),
        )),
        Outcome::ConsumerGone => None,
    };

    send_end(&events, end).await;
}

async fn resolve_written(driver: &mut Driver, timeouts: &Timeouts) {
    if !driver.turn_queued || driver.written_known {
        return;
    }

    let written = timeout(timeouts.kill_grace, &mut driver.turn_written).await;

    driver.facts.turn_sent = matches!(written, Ok(Ok(true)));
    driver.written_known = true;
}

/* stdin EOF asks app-server to exit */
pub async fn stop_process(child: &mut Child, group: ProcessGroup, timeouts: &Timeouts) {
    if timeout(timeouts.interrupt_grace, child.wait())
        .await
        .is_err()
    {
        group.terminate();

        if timeout(timeouts.kill_grace, child.wait()).await.is_err() {
            tracing::warn!("codex ignored SIGTERM; killing its group");
        }
    }

    group.kill();

    match child.wait().await {
        Ok(_) => group.release(),
        Err(error) => tracing::warn!(%error, "could not reap codex process"),
    }
}
