use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::agent_commands::AgentCommand;
use markhor_contract::mcp_server_state::{LoginDone, McpLoginAsk};
use markhor_contract::model_list::ProbedModels;
use markhor_contract::usage_limits::{LimitsSource, ObservedLimits};
use tokio::sync::oneshot;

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

impl<T> Queue<T> {
    fn release(&self, answer: Result<T, ProbeError>) {
        let sender = lock(&self.hanging).pop();

        if let Some(sender) = sender {
            /* a dropped asker needs no answer */
            drop(sender.send(answer));
        }
    }
}

/* a sign-in ask and its done callback */
pub struct LoginSeen {
    pub config_dir: Option<PathBuf>,
    pub thread: Option<String>,
    pub done: Option<LoginDone>,
}

#[derive(Default)]
pub struct FakeProbes {
    logins: Mutex<Vec<LoginSeen>>,
    models: Queue<ProbedModels>,
    model_folders: Mutex<Vec<PathBuf>>,
    limits: Queue<ObservedLimits>,
    commands: Queue<Vec<AgentCommand>>,
    login: Queue<String>,
    limits_unsupported: AtomicBool,
}

impl FakeProbes {
    pub fn push_models(&self, plan: ProbePlan<ProbedModels>) {
        lock(&self.models.plans).push_back(plan);
    }

    pub fn push_limits(&self, plan: ProbePlan<ObservedLimits>) {
        lock(&self.limits.plans).push_back(plan);
    }

    pub fn push_commands(&self, plan: ProbePlan<Vec<AgentCommand>>) {
        lock(&self.commands.plans).push_back(plan);
    }

    /* answers the newest hanging commands probe */
    pub fn release_commands(&self, answer: Result<Vec<AgentCommand>, ProbeError>) {
        self.commands.release(answer);
    }

    pub fn push_login(&self, plan: ProbePlan<String>) {
        lock(&self.login.plans).push_back(plan);
    }

    pub fn login(&self, ask: McpLoginAsk<'_>) -> ProbeReply<String> {
        lock(&self.logins).push(LoginSeen {
            config_dir: ask.config_dir.map(PathBuf::from),
            thread: ask.thread.map(str::to_owned),
            done: Some(ask.done),
        });

        self.login.ask()
    }

    /* the last sign-in's asks, done callback taken */
    pub fn take_login(&self) -> Option<LoginSeen> {
        lock(&self.logins).pop()
    }

    pub fn commands_asked(&self) -> usize {
        *lock(&self.commands.asked)
    }

    pub fn commands(&self) -> ProbeReply<Vec<AgentCommand>> {
        self.commands.ask()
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

    /* models, noting the folder it was asked in */
    pub fn models_in(&self, cwd: &std::path::Path) -> ProbeReply<ProbedModels> {
        lock(&self.model_folders).push(cwd.to_path_buf());

        self.models.ask()
    }

    pub fn models_folders(&self) -> Vec<PathBuf> {
        lock(&self.model_folders).clone()
    }

    pub fn limits(&self) -> ProbeReply<ObservedLimits> {
        self.limits.ask()
    }

    pub fn stop_reporting_limits(&self) {
        self.limits_unsupported.store(true, Ordering::Relaxed);
    }

    pub fn limits_source(&self) -> LimitsSource {
        if self.limits_unsupported.load(Ordering::Relaxed) {
            return LimitsSource::Unsupported;
        }

        LimitsSource::Reported
    }
}
