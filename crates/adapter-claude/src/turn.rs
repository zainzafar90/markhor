use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStderr};
use tokio::sync::{mpsc, watch};
use tokio::time::timeout;
use zenro_contract::adapter::{
    AdapterEvent, ApprovalDecision, QuestionAnswer, TurnEndStatus, TurnRequest,
};

use crate::adapter::Timeouts;
use crate::approval::Approvals;
use crate::drive::{Driver, Outcome};
use crate::ending::{TurnEnd, end_without_result};
use crate::group::ProcessGroup;
use crate::normalize::{Normalizer, Stop};
use crate::reference::ReferenceGuard;
use crate::stdin::spawn_writer;
use crate::wire::user_message_line;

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

        let end = TurnEnd::new(
            TurnEndStatus::Failed,
            Some("agent pipes unavailable".into()),
        );

        send_end(&events, Some(end)).await;

        return;
    };

    let link = spawn_writer(stdin, user_message_line(&request.text));
    let normalizer = Normalizer::new(&request.native_session_id);
    let interrupt_id = format!("zenro-interrupt-{}", request.run_id);

    let mut driver = Driver::new(
        link,
        normalizer,
        events.clone(),
        (interrupt, decisions, answers, shutdown),
        timeouts,
        interrupt_id,
        Approvals::new(guard),
    );

    let outcome = driver.drive(stdout, &mut child, &group).await;

    driver.stdin.close();

    if !matches!(outcome, Outcome::Stopped(Stop::Result(_))) {
        group.kill();
    }

    stop_process(&mut child, group, &timeouts).await;

    let end = match outcome {
        Outcome::Stopped(Stop::Result(end) | Stop::Reject(end)) => Some(end),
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
    if driver.written_known {
        return;
    }

    let written = timeout(timeouts.kill_grace, &mut driver.stdin.written).await;

    driver.facts.prompt_written = matches!(written, Ok(Ok(true)));
    driver.written_known = true;
}

async fn stop_process(child: &mut Child, group: ProcessGroup, timeouts: &Timeouts) {
    if timeout(timeouts.interrupt_grace, child.wait())
        .await
        .is_err()
    {
        group.terminate();

        if timeout(timeouts.kill_grace, child.wait()).await.is_err() {
            tracing::warn!("claude ignored SIGTERM; killing its group");
        }
    }

    group.kill();

    match child.wait().await {
        Ok(_) => group.release(),
        Err(error) => tracing::warn!(%error, "could not reap claude process"),
    }
}

async fn log_stderr(stderr: ChildStderr) {
    let mut lines = BufReader::new(stderr).lines();

    loop {
        match lines.next_line().await {
            Ok(Some(line)) => tracing::debug!(%line, "claude stderr"),
            Ok(None) => return,
            Err(error) => {
                tracing::debug!(%error, "claude stderr read failed");

                return;
            }
        }
    }
}
