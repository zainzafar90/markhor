use std::sync::Arc;

use markhor_contract::adapter::{
    AdapterEvent, AdapterNotes, ApprovalDecision, QuestionAnswer, TurnEndStatus,
};
use markhor_contract::run_end::RunNotice;
use markhor_contract::warm::Parking;
use tokio::sync::{mpsc, watch};

use crate::adapter::Timeouts;
use crate::agent_process::Agent;
use crate::drive::Outcome;
use crate::ending::TurnEnd;
use crate::parked_agent::ParkedClaude;
use crate::process_owner::{ProcessOwner, Replacement, owned_restart, owned_start};
use crate::session_lost::{Respawn, lost_session};
use crate::steer_inbox::SteerInbox;
use crate::turn_input::TurnInput;

#[path = "turn-drive.rs"]
mod prompt;

#[path = "turn-finish.rs"]
mod finish;

use finish::{finish, retire, send_end};
use prompt::drive_prompt;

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
    pub start_owner: Option<ProcessOwner>,
    pub notes: Option<AdapterNotes>,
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
        start_owner,
        notes,
    } = setup;

    let mut channels: Channels = (interrupt, decisions, answers, shutdown);
    /* one fresh start after a lost session */
    /* cuts never fall back to a fresh session */
    let mut may_restart = request.resume && request.cut.is_none();
    let mut inbox = SteerInbox::default();

    inbox.listen(steers);

    if let (Agent::Cold { .. }, Some(owner)) = (&agent, &start_owner)
        && let Err(error) = owned_start(owner, request.run_id, &agent).await
    {
        drop(agent);

        let end = TurnEnd::new(TurnEndStatus::Failed, Some(error.to_string()));

        return send_end(&events, Some(end)).await;
    }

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
            respawn.config_root.as_deref(),
        )
        .await;

        let idle_drift = matches!(outcome, Outcome::ModeDrift) && !driver.carry.busy();
        let lost = may_restart && !warm && lost_session(&outcome, &driver, &mut process).await;

        let replacement = match (idle_drift, lost) {
            (true, _) => Replacement::ModeDrift,
            (false, true) => Replacement::LostSession,
            (false, false) => {
                let parked = (&parking, &events, timeouts, notes);

                return finish(&request, process, driver, outcome, parked).await;
            }
        };

        may_restart = false;
        inbox = driver.steering.inbox;

        channels = (
            driver.interrupt,
            driver.decisions,
            driver.answers,
            driver.shutdown,
        );

        retire(process, &timeouts).await;

        if let Some(end) = cancelled(&channels) {
            return send_end(&events, Some(end)).await;
        }

        match owned_restart(process_owner.as_ref(), &respawn, &request, replacement).await {
            Ok((fresh, spawned)) => {
                let notice = AdapterEvent::Notice(RunNotice::context_lost());

                if replacement == Replacement::LostSession && events.send(notice).await.is_err() {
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

fn cancelled(channels: &Channels) -> Option<TurnEnd> {
    let shutdown = channels.3.has_changed().is_err();

    if !shutdown && !*channels.0.borrow() {
        return None;
    }

    let error = shutdown.then(|| "adapter shut down".to_owned());

    Some(TurnEnd::new(TurnEndStatus::Interrupted, error))
}
