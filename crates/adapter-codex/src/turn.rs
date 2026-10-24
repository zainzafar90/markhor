use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStderr};
use tokio::sync::{mpsc, watch};
use tokio::time::timeout;
use zenro_contract::adapter::{
    AdapterEvent, ApprovalDecision, QuestionAnswer, TurnEndStatus, TurnRequest,
};

use crate::adapter::Timeouts;
use crate::drive::{Driver, Outcome, Stop};
use crate::ending::{TurnEnd, end_without_result};
use crate::group::ProcessGroup;
use crate::reference::ReferenceGuard;
use crate::session::Session;
use crate::stdin::spawn_writer;

pub struct TurnSetup {
    pub request: TurnRequest,
    pub guard: ReferenceGuard,
    pub child: Child,
    pub group: ProcessGroup,
    pub events: mpsc::Sender<AdapterEvent>,
    pub interrupt: watch::Receiver<bool>,
    pub decisions: mpsc::Receiver<ApprovalDecision>,
    pub answers: mpsc::Receiver<QuestionAnswer>,
    pub shutdown: watch::Receiver<()>,
    pub timeouts: Timeouts,
}

pub async fn run_turn(setup: TurnSetup) {
    let TurnSetup {
        request,
        guard,
        mut child,
        group,
        events,
        interrupt,
        decisions,
        answers,
        shutdown,
        timeouts,
    } = setup;

    if let Some(stderr) = child.stderr.take() {
        tokio::spawn(log_stderr(stderr));
    }

    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        group.kill();
        stop_process(&mut child, group, &timeouts).await;
        send_end(&events, Some(TurnEnd::failed("agent pipes unavailable"))).await;

        return;
    };

    let mut driver = Driver::new(
        spawn_writer(stdin),
        Session::new(request),
        events.clone(),
        (interrupt, shutdown, decisions, answers),
        timeouts,
        guard,
    );

    let outcome = driver.drive(stdout, &mut child, &group).await;

    driver.stdin.close();

    if !matches!(outcome, Outcome::Stopped(Stop::Turn(_))) {
        group.kill();
    }

    stop_process(&mut child, group, &timeouts).await;

    let end = match outcome {
        Outcome::Stopped(Stop::Turn(end) | Stop::Reject(end)) => Some(end),
        Outcome::NoResult(reason) => {
            resolve_written(&mut driver, &timeouts).await;

            Some(end_without_result(driver.facts, reason))
        }
        Outcome::AdapterGone => Some(TurnEnd::new(
            TurnEndStatus::Interrupted,
            Some("adapter shut down".into()),
        )),
        Outcome::ConsumerGone => None,
    };

    send_end(&events, end).await;
}

async fn send_end(events: &mpsc::Sender<AdapterEvent>, end: Option<TurnEnd>) {
    let Some(end) = end else {
        return;
    };

    if events.send(end.into_event()).await.is_err() {
        tracing::debug!("turn ended after its receiver closed");
    }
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
async fn stop_process(child: &mut Child, group: ProcessGroup, timeouts: &Timeouts) {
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

pub async fn log_stderr(stderr: ChildStderr) {
    let mut lines = BufReader::new(stderr).lines();

    loop {
        match lines.next_line().await {
            Ok(Some(line)) => tracing::debug!(%line, "codex stderr"),
            Ok(None) => return,
            Err(error) => {
                tracing::debug!(%error, "codex stderr read failed");

                return;
            }
        }
    }
}
