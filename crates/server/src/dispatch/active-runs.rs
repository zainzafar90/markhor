use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use tokio::sync::{mpsc, watch};
use zenro_contract::adapter::ApprovalDecision;
use zenro_contract::ids::RunId;

struct ActiveRun {
    interrupt: watch::Sender<bool>,
    decisions: Option<mpsc::Sender<ApprovalDecision>>,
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
        };

        self.lock().insert(run_id, run);

        receiver
    }

    pub fn attach_decisions(&self, run_id: RunId, decisions: mpsc::Sender<ApprovalDecision>) {
        match self.lock().get_mut(&run_id) {
            Some(run) => run.decisions = Some(decisions),
            None => tracing::warn!(%run_id, "decisions for a run this process does not own"),
        }
    }

    pub fn decisions(&self, run_id: RunId) -> Option<mpsc::Sender<ApprovalDecision>> {
        self.lock()
            .get(&run_id)
            .and_then(|run| run.decisions.clone())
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

    pub fn count(&self) -> usize {
        self.lock().len()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<RunId, ActiveRun>> {
        match self.runs.lock() {
            Ok(runs) => runs,
            Err(poisoned) => poisoned.into_inner(),
        }
    }
}
