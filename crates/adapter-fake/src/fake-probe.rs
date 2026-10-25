use std::collections::VecDeque;
use std::sync::Mutex;

use tokio::sync::oneshot;
use zenro_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use zenro_contract::model_list::ProbedModels;
use zenro_contract::usage_limits::ObservedLimits;

use crate::fake_lock::lock;

/* Hang keeps the sender: no reply ever */
#[derive(Debug, Clone)]
pub enum ProbePlan<T> {
    Answer(Result<T, ProbeError>),
    Hang,
}

/* nothing queued: the probe is Unsupported */
struct Queue<T> {
    plans: Mutex<VecDeque<ProbePlan<T>>>,
    asked: Mutex<usize>,
    hanging: Mutex<Vec<oneshot::Sender<Result<T, ProbeError>>>>,
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self {
            plans: Mutex::new(VecDeque::new()),
            asked: Mutex::new(0),
            hanging: Mutex::new(Vec::new()),
        }
    }
}

impl<T> Queue<T> {
    fn ask(&self) -> ProbeReply<T> {
        *lock(&self.asked) += 1;

        match lock(&self.plans).pop_front() {
            Some(ProbePlan::Answer(answer)) => probe_answer(answer),
            Some(ProbePlan::Hang) => {
                let (sender, receiver) = oneshot::channel();

                lock(&self.hanging).push(sender);

                receiver
            }
            None => probe_answer(Err(ProbeError::Unsupported)),
        }
    }
}

#[derive(Default)]
pub struct FakeProbes {
    models: Queue<ProbedModels>,
    limits: Queue<ObservedLimits>,
}

impl FakeProbes {
    pub fn push_models(&self, plan: ProbePlan<ProbedModels>) {
        lock(&self.models.plans).push_back(plan);
    }

    pub fn push_limits(&self, plan: ProbePlan<ObservedLimits>) {
        lock(&self.limits.plans).push_back(plan);
    }

    pub fn models_asked(&self) -> usize {
        *lock(&self.models.asked)
    }

    pub fn limits_asked(&self) -> usize {
        *lock(&self.limits.asked)
    }

    pub fn models(&self) -> ProbeReply<ProbedModels> {
        self.models.ask()
    }

    pub fn limits(&self) -> ProbeReply<ObservedLimits> {
        self.limits.ask()
    }
}
