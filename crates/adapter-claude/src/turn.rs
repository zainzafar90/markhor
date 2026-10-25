use std::sync::Arc;

use tokio::sync::{mpsc, watch};
use tokio::time::timeout;
use zenro_contract::adapter::{
    AdapterEvent, ApprovalDecision, QuestionAnswer, TurnEndStatus, TurnRequest,
};
use zenro_contract::warm::Parking;

use crate::adapter::Timeouts;
use crate::agent_process::{Agent, ClaudeProcess, stop_process};
use crate::approval::Approvals;
use crate::drive::{Driver, Outcome};
use crate::ending::{TurnEnd, end_without_result};
use crate::normalize::{Normalizer, Stop};
use crate::stdin::StdinLink;
use crate::wire::user_message_line;

pub struct TurnSetup {
    pub request: TurnRequest,
    pub agent: Agent,
    pub parking: Arc<Parking<ClaudeProcess>>,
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
        agent,
        parking,
        events,
        interrupt,
        decisions,
        answers,
        shutdown,
        timeouts,
    } = setup;

    let warm = matches!(agent, Agent::Warm(_));

    let mut process = match agent.open(&timeouts).await {
        Ok(process) => process,
        Err(end) => {
            send_end(&events, Some(end)).await;

            return;
        }
    };

    process.stdin.prompt(user_message_line(&request.text));

    let mut driver = Driver::new(
        process.stdin,
        Normalizer::new(&request.native_session_id),
        events.clone(),
        (interrupt, decisions, answers, shutdown),
        timeouts,
        format!("zenro-interrupt-{}", request.run_id),
        Approvals::new(process.guard.clone()),
    );

    driver.warm = warm;

    let outcome = driver
        .drive(&mut process.stdout, &mut process.child, &process.group)
        .await;

    process.stdin = driver.stdin;

    if request.keep_warm && completed_by_agent(&outcome) && process.alive() {
        parking.park(request.conversation_id, process);

        if events.send(AdapterEvent::Parked).await.is_err() {
            tracing::debug!("parked after the turn receiver closed");
        }

        send_end(&events, Some(TurnEnd::new(TurnEndStatus::Completed, None))).await;

        return;
    }

    let ClaudeProcess {
        mut child,
        group,
        mut stdin,
        ..
    } = process;

    stdin.close();

    if !matches!(outcome, Outcome::Stopped(Stop::Result(_))) {
        group.kill();
    }

    stop_process(&mut child, group, &timeouts).await;

    let end = match outcome {
        Outcome::Stopped(Stop::Result(end) | Stop::Reject(end)) => Some(end),
        Outcome::NoResult(reason) => {
            if !driver.written_known {
                driver.facts.prompt_written = written_in_time(&mut stdin, &timeouts).await;
            }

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

fn completed_by_agent(outcome: &Outcome) -> bool {
    matches!(
        outcome,
        Outcome::Stopped(Stop::Result(end)) if end.status == TurnEndStatus::Completed
    )
}

async fn send_end(events: &mpsc::Sender<AdapterEvent>, end: Option<TurnEnd>) {
    let Some(end) = end else {
        return;
    };

    if events.send(end.into_event()).await.is_err() {
        tracing::debug!("turn ended after its receiver closed");
    }
}

async fn written_in_time(stdin: &mut StdinLink, timeouts: &Timeouts) -> bool {
    let written = timeout(timeouts.kill_grace, &mut stdin.written).await;

    matches!(written, Ok(Ok(true)))
}
