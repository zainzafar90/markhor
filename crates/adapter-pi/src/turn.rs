use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStderr};
use tokio::sync::mpsc;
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
    pub child: Child,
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
        mut child,
        group,
        events,
        channels,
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

    stop_process(&mut child, group, &timeouts).await;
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
    if driver.prompt_ack.is_some() || driver.written_known {
        return;
    }

    let written = timeout(timeouts.kill_grace, &mut driver.prompt_written).await;

    driver.facts.prompt_sent = matches!(written, Ok(Ok(true)));
    driver.written_known = true;
}

/* stdin EOF asks pi to shut down; reap last */
async fn stop_process(child: &mut Child, group: ProcessGroup, timeouts: &Timeouts) {
    let mut exited = timeout(timeouts.interrupt_grace, group.leader_exit())
        .await
        .is_ok();

    if !exited {
        group.terminate();
        exited = timeout(timeouts.kill_grace, group.leader_exit())
            .await
            .is_ok();
    }

    if !exited {
        tracing::warn!("pi ignored SIGTERM; killing its group");
    }

    /* the unreaped leader still pins the group id */
    group.kill();

    let reaped = child.wait().await;

    group.leader_reaped();

    match reaped {
        Ok(_) => group.release(),
        Err(error) => tracing::warn!(%error, "could not reap pi process"),
    }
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
