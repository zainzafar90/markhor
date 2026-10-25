use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::ChildStderr;
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tokio::time::timeout;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};

use crate::adapter::Timeouts;
use crate::drive_state::{Channels, Driver, Outcome};
use crate::ending::{TurnEnd, end_without_result};
use crate::extension::GuardExtension;
use crate::group::ProcessGroup;
use crate::reference::ReferenceGuard;
use crate::stdin::spawn_writer;

pub struct TurnSetup {
    pub request: TurnRequest,
    pub guard: ReferenceGuard,
    /* kept until pi exits */
    pub extension: Option<GuardExtension>,
    pub group: ProcessGroup,
    pub events: mpsc::Sender<AdapterEvent>,
    pub channels: Channels,
    pub timeouts: Timeouts,
}

pub async fn run_turn(setup: TurnSetup) {
    let TurnSetup {
        request,
        guard,
        extension,
        mut group,
        events,
        channels,
        timeouts,
    } = setup;

    /* dropping it aborts the pipe tasks */
    let mut tasks = JoinSet::new();
    let (stdin, stdout, stderr) = group.pipes();

    if let Some(stderr) = stderr {
        tasks.spawn(log_stderr(stderr));
    }

    let (Some(stdin), Some(stdout)) = (stdin, stdout) else {
        group.kill();

        let cleanup = group.stop(&timeouts).await;
        let end = TurnEnd::failed("agent pipes unavailable").after(cleanup);

        send_end(&events, Some(end)).await;

        return;
    };

    let mut driver = Driver::new(
        spawn_writer(stdin, &mut tasks),
        request,
        events.clone(),
        channels,
        timeouts,
        guard,
    );

    let outcome = driver.drive(stdout, &group).await;

    driver.stdin.close();

    if !matches!(outcome, Outcome::Stopped(_)) {
        group.kill();
    }

    let cleanup = group.stop(&timeouts).await;

    drop(extension);

    if !matches!(outcome, Outcome::ConsumerGone) && !driver.flush().await {
        return;
    }

    let end = match outcome {
        Outcome::Stopped(end) => Some(end),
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

    send_end(&events, end.map(|end| end.after(cleanup))).await;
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
    if driver.prompt_ack.is_some() || driver.written_known {
        return;
    }

    let written = timeout(timeouts.kill_grace, &mut driver.prompt_written).await;

    driver.facts.prompt_sent = matches!(written, Ok(Ok(true)));
    driver.written_known = true;
}

async fn log_stderr(stderr: ChildStderr) {
    let mut lines = BufReader::new(stderr).lines();

    loop {
        match lines.next_line().await {
            Ok(Some(line)) => tracing::debug!(%line, "pi stderr"),
            Ok(None) => return,
            Err(error) => {
                tracing::debug!(%error, "pi stderr read failed");

                return;
            }
        }
    }
}
