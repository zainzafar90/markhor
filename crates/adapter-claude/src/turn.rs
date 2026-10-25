use std::sync::Arc;

use serde_json::Value;
use tokio::sync::{mpsc, watch};
use zenro_contract::adapter::{
    AdapterEvent, ApprovalDecision, QuestionAnswer, TurnEndStatus, TurnRequest,
};
use zenro_contract::run_end::RunNotice;
use zenro_contract::warm::Parking;

use crate::adapter::Timeouts;
use crate::agent_process::{Agent, Applied, ClaudeProcess, stop_process};
use crate::approval::Approvals;
use crate::drive::{Driver, Outcome};
use crate::ending::TurnEnd;
use crate::normalize::Normalizer;
use crate::parked_agent::ParkedClaude;
use crate::process_owner::{ProcessOwner, owned_restart};
use crate::session_lost::{Respawn, lost_session};
use crate::stdin::StdinLink;
use crate::steer_inbox::SteerInbox;
use crate::turn_input::TurnInput;
use crate::wire_control::user_message_line;

#[path = "turn-finish.rs"]
mod finish;

use finish::{finish, send_end};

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
    pub respawn: Respawn,
    pub process_owner: Option<ProcessOwner>,
}

type Channels = (
    watch::Receiver<bool>,
    mpsc::Receiver<ApprovalDecision>,
    mpsc::Receiver<QuestionAnswer>,
    watch::Receiver<()>,
);

pub async fn run_turn(setup: TurnSetup) {
    let TurnSetup {
        input:
            TurnInput {
                mut request,
                content,
                steers,
            },
        mut agent,
        parking,
        events,
        interrupt,
        decisions,
        answers,
        shutdown,
        timeouts,
        respawn,
        process_owner,
    } = setup;
    let mut channels: Channels = (interrupt, decisions, answers, shutdown);
    /* one fresh start after a lost session */
    let mut may_restart = request.resume;
    let mut inbox = SteerInbox::default();

    inbox.listen(steers);

    loop {
        if events.is_closed() {
            return;
        }

        if let Some(end) = cancelled(&channels) {
            drop(agent);

            return send_end(&events, Some(end)).await;
        }

        let warm = matches!(agent, Agent::Warm(_));
        let mut process = match agent.open(&timeouts).await {
            Ok(process) => process,
            Err(end) => return send_end(&events, Some(end)).await,
        };
        let prompt = (&content, inbox);
        let (driver, outcome) = drive_prompt(
            &request,
            prompt,
            &mut process,
            &events,
            (channels, timeouts),
            warm,
        )
        .await;

        if !(may_restart && !warm && lost_session(&outcome, &driver, &mut process).await) {
            let parked = (&parking, &events, timeouts);

            return finish(&request, process, driver, outcome, parked).await;
        }

        may_restart = false;
        inbox = driver.steering.inbox;
        channels = (
            driver.interrupt,
            driver.decisions,
            driver.answers,
            driver.shutdown,
        );
        retire(process, &timeouts).await;

        match owned_restart(process_owner.as_ref(), &respawn, &request).await {
            Ok((fresh, spawned)) => {
                let notice = AdapterEvent::Notice(RunNotice::context_lost());

                if events.send(notice).await.is_err() {
                    return;
                }

                request = fresh;
                agent = spawned;
            }
            Err(error) => {
                let end = TurnEnd::new(TurnEndStatus::Failed, Some(error.to_string()));

                return send_end(&events, Some(end)).await;
            }
        }
    }
}

/* the prompt uuid is the run id */
async fn drive_prompt(
    request: &TurnRequest,
    (content, inbox): (&Value, SteerInbox),
    process: &mut ClaudeProcess,
    events: &mpsc::Sender<AdapterEvent>,
    (channels, timeouts): (Channels, Timeouts),
    warm: bool,
) -> (Driver, Outcome) {
    let prompt = request.run_id.to_string();
    let stdin = std::mem::replace(&mut process.stdin, StdinLink::closed());
    let mut driver = Driver::new(
        stdin,
        Normalizer::new(&request.native_session_id),
        events.clone(),
        channels,
        timeouts,
        format!("zenro-interrupt-{}", request.run_id),
        Approvals::new(process.guard.clone()),
    );

    driver.warm = warm;
    driver.steering.inbox = inbox;
    driver.carry = std::mem::take(&mut process.carry);

    let resumed = match warm {
        true => driver.resume(request, &prompt).await,
        false => {
            driver.carry.applied = Applied::of(request);

            None
        }
    };
    let outcome = match resumed {
        Some(outcome) => outcome,
        None => {
            driver
                .stdin
                .prompt(user_message_line(content.clone(), &prompt));
            driver
                .drive(&mut process.stdout, &mut process.child, &process.group)
                .await
        }
    };

    (driver, outcome)
}

fn cancelled(channels: &Channels) -> Option<TurnEnd> {
    let shutdown = channels.3.has_changed().is_err();

    if !shutdown && !*channels.0.borrow() {
        return None;
    }

    let error = shutdown.then(|| "adapter shut down".to_owned());

    Some(TurnEnd::new(TurnEndStatus::Interrupted, error))
}

async fn retire(process: ClaudeProcess, timeouts: &Timeouts) {
    let ClaudeProcess {
        mut child, group, ..
    } = process;

    group.kill();
    stop_process(&mut child, group, timeouts).await;
}
