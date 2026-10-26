use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use tokio::sync::{mpsc, watch};
use zenro_contract::adapter::{ApprovalDecision, QuestionAnswer, SteerInput};
use zenro_contract::ids::RunId;

use crate::command::decline::Declined;
use crate::sync::poison_lock::lock;

struct ActiveRun {
    interrupt: watch::Sender<bool>,
    decisions: Option<mpsc::Sender<ApprovalDecision>>,
    answers: Option<mpsc::Sender<QuestionAnswer>>,
    steers: Option<mpsc::Sender<SteerInput>>,
}

/* registered before claim, removed after end */
#[derive(Default)]
pub struct ActiveRuns {
    runs: Mutex<HashMap<RunId, ActiveRun>>,
}

impl ActiveRuns {
    pub fn register(&self, run_id: RunId) -> watch::Receiver<bool> {
        let (interrupt, receiver) = watch::channel(false);
        let run = ActiveRun {
            interrupt,
            decisions: None,
            answers: None,
            steers: None,
        };

        self.lock().insert(run_id, run);

        receiver
    }

    pub fn attach_replies(
        &self,
        run_id: RunId,
        decisions: mpsc::Sender<ApprovalDecision>,
        answers: mpsc::Sender<QuestionAnswer>,
        steers: mpsc::Sender<SteerInput>,
    ) {
        match self.lock().get_mut(&run_id) {
            Some(run) => {
                run.decisions = Some(decisions);
                run.answers = Some(answers);
                run.steers = Some(steers);
            }
            None => tracing::warn!(%run_id, "replies for a run this process does not own"),
        }
    }

    pub fn decisions(&self, run_id: RunId) -> Option<mpsc::Sender<ApprovalDecision>> {
        self.lock()
            .get(&run_id)
            .and_then(|run| run.decisions.clone())
    }

    pub fn answers(&self, run_id: RunId) -> Option<mpsc::Sender<QuestionAnswer>> {
        self.lock().get(&run_id).and_then(|run| run.answers.clone())
    }

    /* never blocks; an unsent steer is requeued at end */
    pub fn steer(&self, run_id: RunId, declined: Declined, steer: SteerInput) {
        let command_id = steer.command_id;
        let runs = self.lock();
        let Some(run) = runs.get(&run_id) else {
            tracing::warn!(%run_id, %command_id, "steer for a run this process does not own");

            return;
        };

        for decision in declined.decisions {
            let sent = run
                .decisions
                .as_ref()
                .map(|decisions| decisions.try_send(decision));

            if !matches!(sent, Some(Ok(()))) {
                tracing::warn!(%run_id, %command_id, "declined approval not handed to the agent");
            }
        }

        for answer in declined.answers {
            let sent = run.answers.as_ref().map(|answers| answers.try_send(answer));

            if !matches!(sent, Some(Ok(()))) {
                tracing::warn!(%run_id, %command_id, "skipped question not handed to the agent");
            }
        }

        let sent = match run.steers.as_ref() {
            Some(steers) => steers.try_send(steer).map_err(|error| error.to_string()),
            None => Err("no live turn in this process".to_owned()),
        };

        if let Err(reason) = sent {
            tracing::warn!(%run_id, %command_id, %reason, "steer not handed to the agent");
        }
    }

    pub fn interrupt(&self, run_id: RunId) {
        match self.lock().get(&run_id) {
            Some(run) => {
                run.interrupt.send_replace(true);
            }
            None => tracing::warn!(%run_id, "interrupt for a run this process does not own"),
        }
    }

    pub fn interrupt_all(&self) -> usize {
        let runs = self.lock();

        for run in runs.values() {
            run.interrupt.send_replace(true);
        }

        runs.len()
    }

    pub fn remove(&self, run_id: RunId) {
        self.lock().remove(&run_id);
    }

    pub fn is_active(&self, run_id: RunId) -> bool {
        self.lock().contains_key(&run_id)
    }

    pub fn count(&self) -> usize {
        self.lock().len()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<RunId, ActiveRun>> {
        lock(&self.runs)
    }
}
