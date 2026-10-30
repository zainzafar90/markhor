use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::agent_stdout_lines::AgentLines;
use tokio::io::AsyncWriteExt;
use tokio::process::ChildStdin;
use tokio::sync::mpsc;

use crate::ending::{TurnEnd, end_without_result};
use crate::group::ProcessGroup;
use crate::stderr_drain::StderrDrain;
use crate::timeouts::Timeouts;
use crate::turn_state::{Channels, Driver, Outcome};

pub struct TurnSetup {
    pub group: ProcessGroup,
    /* written to stdin: argv would show it */
    pub prompt: String,
    pub events: mpsc::Sender<AdapterEvent>,
    pub channels: Channels,
    pub timeouts: Timeouts,
}

pub async fn run_turn(setup: TurnSetup) {
    let TurnSetup {
        mut group,
        prompt,
        events,
        channels,
        timeouts,
    } = setup;
    let (stdin, stdout, stderr) = group.pipes();

    let (Some(stdin), Some(stdout)) = (stdin, stdout) else {
        group.kill();

        let cleanup = group.stop(&timeouts).await;
        let end = TurnEnd::failed("agent pipes unavailable").after(cleanup);

        return send_end(&events, Some(end)).await;
    };

    tokio::spawn(write_prompt(stdin, prompt));

    let mut stderr = StderrDrain::start(stderr);
    let mut lines = AgentLines::new(stdout);
    let mut driver = Driver::new(events.clone(), channels, timeouts);
    let outcome = driver.drive(&mut lines, &group).await;

    if !matches!(outcome, Outcome::Result(_)) {
        group.kill();
    }

    let cleanup = group.stop(&timeouts).await;
    let exit = group.exit_status();

    drop(group);

    if !matches!(outcome, Outcome::ConsumerGone) && !driver.flush().await {
        return;
    }

    let end = match outcome {
        Outcome::Result(end) => Some(end),
        Outcome::NoResult(reason) => {
            let exited = reason.is_none();
            let end = end_without_result(driver.facts, reason);

            match exited {
                true => Some(
                    stderr
                        .explain(end, exit, driver.facts.saw_turn_output)
                        .await,
                ),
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

async fn write_prompt(mut stdin: ChildStdin, prompt: String) {
    let written = stdin.write_all(prompt.as_bytes()).await;

    if let Err(error) = written.and(stdin.shutdown().await) {
        tracing::debug!(%error, "cursor-agent closed stdin before the prompt was read");
    }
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
