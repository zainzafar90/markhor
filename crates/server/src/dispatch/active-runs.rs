use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use tokio::sync::watch;
use zenro_contract::ids::RunId;

/* registered before claim, removed after end */
#[derive(Default)]
pub struct ActiveRuns {
    runs: Mutex<HashMap<RunId, watch::Sender<bool>>>,
}

impl ActiveRuns {
    pub fn register(&self, run_id: RunId) -> watch::Receiver<bool> {
        let (sender, receiver) = watch::channel(false);

        self.lock().insert(run_id, sender);

        receiver
    }

    pub fn interrupt(&self, run_id: RunId) {
        match self.lock().get(&run_id) {
            Some(sender) => {
                sender.send_replace(true);
            }
            None => tracing::warn!(%run_id, "interrupt for a run this process does not own"),
        }
    }

    pub fn interrupt_all(&self) -> usize {
        let runs = self.lock();

        for sender in runs.values() {
            sender.send_replace(true);
        }

        runs.len()
    }

    pub fn remove(&self, run_id: RunId) {
        self.lock().remove(&run_id);
    }

    pub fn count(&self) -> usize {
        self.lock().len()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<RunId, watch::Sender<bool>>> {
        match self.runs.lock() {
            Ok(runs) => runs,
            Err(poisoned) => poisoned.into_inner(),
        }
    }
}
