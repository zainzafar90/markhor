use std::sync::Arc;

use tokio::sync::{mpsc, watch};
use tokio::time::timeout;
use zenro_contract::adapter::{AdapterEvent, ApprovalDecision, QuestionAnswer, TurnEndStatus};
use zenro_contract::warm::Parking;

use crate::adapter::Timeouts;
use crate::agent_process::{Agent, Applied, ClaudeProcess, stop_process};
use crate::approval::Approvals;
use crate::drive::{Driver, Outcome};
use crate::ending::{TurnEnd, end_without_result};
use crate::normalize::{Normalizer, Stop};
use crate::parked_agent::ParkedClaude;
use crate::stdin::StdinLink;
use crate::turn_input::TurnInput;
use crate::wire_control::user_message_line;

pub struct TurnSetup {
    pub input: TurnInput,
    pub agent: Agent,
    pub parking: Arc<Parking<ParkedClaude>>,
    pub events: mpsc::Sender<AdapterEvent>,
    pub interrupt: watch::Receiver<bool>,
    pub decisions: mpsc::Receiver<ApprovalDecision>,
    pub answers: mpsc::Receiver<QuestionAnswer>,
    pub shutdown: watch::Receiver<()>,
    pub timeouts: Timeouts,
}

pub async fn run_turn(setup: TurnSetup) {
    let TurnSetup {
        input: TurnInput {
            request,
            content,
            steers,
        },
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

    let prompt = uuid::Uuid::now_v7().to_string();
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
    driver.steering.inbox.listen(steers);
    driver.carry = std::mem::take(&mut process.carry);

    let resumed = match warm {
        true => driver.resume(&request, &prompt).await,
        false => {
            driver.carry.applied = Applied::of(&request);

            None
        }
    };
    let outcome = match resumed {
        Some(outcome) => outcome,
        None => {
            driver.stdin.prompt(user_message_line(content, &prompt));
            driver
                .drive(&mut process.stdout, &mut process.child, &process.group)
                .await
        }
    };

    let parkable = request.keep_warm && !driver.plan_switched && driver.steering.settled();

    process.stdin = driver.stdin;
    process.carry = std::mem::take(&mut driver.carry);
    process.carry.model = driver.normalizer.model().map(str::to_owned);
    process.carry.wake_open = false;

    if parkable && completed_by_agent(&outcome) && process.alive() {
        let parked = ParkedClaude::park(process, timeouts);
        let end = TurnEnd::new(TurnEndStatus::Completed, None).into_event();

        parking
            .park_and_report(request.conversation_id, parked, &events, end)
            .await;

        return;
    }

    let ClaudeProcess {
        mut child,
        group,
        mut stdin,
        ..
    } = process;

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
