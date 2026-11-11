use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use markhor_contract::adapter::{ApprovalDecision, QuestionAnswer, SteerInput};
use markhor_contract::ids::RunId;
use tokio::sync::{mpsc, oneshot, watch};

use crate::command::decline::Declined;
use crate::dispatch::active_run_delivery::{Job, ReplyChannels, spawn_delivery};
use crate::sync::poison_lock::lock;

struct ActiveRun {
    interrupt: watch::Sender<bool>,
    deliveries: Option<mpsc::UnboundedSender<Job>>,
    stops: Option<mpsc::Sender<String>>,
    /* dropped with the run: stops its delivery task */
    _ended: Option<oneshot::Sender<()>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum StopTaskError {
    NoRun,
    Unsupported,
    /* the agent is not taking stops */
    Busy,
}

/* registered before claim, removed after end */
#[derive(Default)]
pub struct ActiveRuns {
    runs: Mutex<HashMap<RunId, ActiveRun>>,
    /* set only under the runs lock */
    gated: AtomicBool,
}

/* new runs are refused until dropped */
pub struct RunGate<'a> {
    runs: &'a ActiveRuns,
}

impl Drop for RunGate<'_> {
    fn drop(&mut self) {
        self.runs.gated.store(false, Ordering::SeqCst);
    }
}

impl ActiveRuns {
    pub fn register(&self, run_id: RunId) -> Option<watch::Receiver<bool>> {
        let mut runs = self.lock();

        if self.gated.load(Ordering::SeqCst) {
            return None;
        }

        let (interrupt, receiver) = watch::channel(false);
        let run = ActiveRun {
            interrupt,
            deliveries: None,
            stops: None,
            _ended: None,
        };

        runs.insert(run_id, run);

        Some(receiver)
    }

    pub fn gate_when_idle(&self) -> Result<RunGate<'_>, usize> {
        let runs = self.lock();

        if !runs.is_empty() {
            return Err(runs.len());
        }

        self.gated.store(true, Ordering::SeqCst);

        Ok(RunGate { runs: self })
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
                let channels = ReplyChannels {
                    decisions,
                    answers,
                    steers,
                };
                let (ended, stop) = oneshot::channel();

                run.deliveries = Some(spawn_delivery(run_id, channels, stop));
                run._ended = Some(ended);
            }
            None => tracing::warn!(%run_id, "replies for a run this process does not own"),
        }
    }

    pub fn attach_stops(&self, run_id: RunId, stops: Option<mpsc::Sender<String>>) {
        if let Some(run) = self.lock().get_mut(&run_id) {
            run.stops = stops;
        }
    }

    /* never blocks; the agent acts at once */
    pub fn stop_task(&self, run_id: RunId, task_id: String) -> Result<(), StopTaskError> {
        let runs = self.lock();
        let stops = runs
            .get(&run_id)
            .ok_or(StopTaskError::NoRun)?
            .stops
            .as_ref()
            .ok_or(StopTaskError::Unsupported)?;

        stops.try_send(task_id).map_err(|_| StopTaskError::Busy)
    }

    /* never blocks; untaken jobs drop with their ack */
    pub fn deliver(&self, run_id: RunId, job: Job) {
        let runs = self.lock();
        let Some(run) = runs.get(&run_id) else {
            tracing::warn!(%run_id, "reply for a run this process does not own");

            return;
        };
        let Some(deliveries) = run.deliveries.as_ref() else {
            tracing::warn!(%run_id, "reply not handed to the agent: no live turn");

            return;
        };

        if deliveries.send(job).is_err() {
            tracing::warn!(%run_id, "reply not handed to the agent: delivery stopped");
        }
    }

    /* an unsent steer is requeued at end */
    pub fn steer(&self, run_id: RunId, declined: Declined, steer: SteerInput) {
        self.deliver(run_id, Job::Steer { declined, steer });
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

    /* the run's stop channel is still open */
    pub fn takes_stops(&self, run_id: RunId) -> bool {
        let runs = self.lock();

        (runs.get(&run_id).and_then(|run| run.stops.as_ref())).is_some_and(|s| !s.is_closed())
    }

    pub fn count(&self) -> usize {
        self.lock().len()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<RunId, ActiveRun>> {
        lock(&self.runs)
    }
}

#[cfg(test)]
#[path = "active-runs-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "active-runs-stop-tests.rs"]
mod stop_tests;

#[cfg(test)]
#[path = "active-runs-order-tests.rs"]
mod order_tests;
