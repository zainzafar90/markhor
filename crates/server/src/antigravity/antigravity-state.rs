use std::time::{Duration, Instant};

use markhor_adapter_acp::{AuthState, SignInLink};
use markhor_contract::antigravity::AntigravityProblem;
use tokio::sync::watch;

const AUTH_TTL: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Install,
    SignIn,
}

/* one job at once, with cancel signal */
pub enum Job {
    Idle,
    Running(Kind, watch::Sender<bool>),
}

pub struct State {
    pub job: Job,
    pub problem: Option<AntigravityProblem>,
    auth: Option<(Instant, AuthState)>,
    /* Google page of the sign-in now waiting */
    link: Option<SignInLink>,
}

impl State {
    pub fn new() -> Self {
        Self {
            job: Job::Idle,
            problem: None,
            auth: None,
            link: None,
        }
    }

    pub fn running(&self) -> Option<Kind> {
        match &self.job {
            Job::Idle => None,
            Job::Running(kind, _) => Some(*kind),
        }
    }

    /* the caller must have checked that nothing runs */
    pub fn begin(&mut self, kind: Kind) -> watch::Receiver<bool> {
        let (stop, cancel) = watch::channel(false);

        self.job = Job::Running(kind, stop);
        self.problem = None;
        self.auth = None;
        self.link = None;

        cancel
    }

    pub fn end(&mut self, problem: Option<AntigravityProblem>) {
        self.job = Job::Idle;
        self.problem = problem;
        self.auth = None;
        self.link = None;
    }

    pub fn set_link(&mut self, link: SignInLink) {
        if self.running() == Some(Kind::SignIn) {
            self.link = Some(link);
        }
    }

    pub fn link(&self) -> Option<SignInLink> {
        self.link.clone()
    }

    pub fn cancel(&self) -> bool {
        match &self.job {
            Job::Idle => false,
            Job::Running(_, stop) => stop.send(true).is_ok(),
        }
    }

    pub fn remember(&mut self, state: AuthState) {
        self.auth = Some((Instant::now(), state));
    }

    pub fn fresh_auth(&self) -> Option<AuthState> {
        self.auth
            .filter(|(at, _)| at.elapsed() < AUTH_TTL)
            .map(|(_, state)| state)
    }
}

#[cfg(test)]
#[path = "antigravity-state-tests.rs"]
mod tests;
