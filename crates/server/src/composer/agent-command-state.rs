use std::time::Duration;

use markhor_contract::adapter::ProbeError;
use markhor_contract::agent_commands::AgentCommand;
use tokio::sync::oneshot::error::RecvError;
use tokio::time::Instant;

use super::Listed;
use crate::models::catalog::wall_clock_now;

const RETRY_DELAY: Duration = Duration::from_secs(5);

struct Cached {
    commands: Vec<AgentCommand>,
    fetched: Instant,
    fetched_at: Option<String>,
}

#[derive(Default)]
pub struct State {
    cached: Option<Cached>,
    failure: Option<(Instant, String)>,
}

impl State {
    pub fn fresh(&self, ttl: Duration) -> Option<Listed> {
        let now = Instant::now();

        if let Some((retry, problem)) = &self.failure
            && *retry > now
        {
            return Some(self.listed(Some(problem.clone())));
        }

        self.cached
            .as_ref()
            .filter(|cached| now.saturating_duration_since(cached.fetched) < ttl)
            .map(|_| self.listed(None))
    }

    pub fn answer(
        &mut self,
        answer: Result<Result<Vec<AgentCommand>, ProbeError>, RecvError>,
    ) -> Listed {
        let commands = match answer {
            Ok(Ok(commands)) => commands,
            Ok(Err(ProbeError::Unsupported)) => Vec::new(),
            Ok(Err(error)) => return self.failed(error.to_string()),
            Err(_) => return self.failed("command list dropped its reply".into()),
        };

        self.set(commands);

        self.listed(None)
    }

    /* true if the list changed */
    pub fn replace(&mut self, commands: Vec<AgentCommand>) -> bool {
        let changed = self
            .cached
            .as_ref()
            .is_none_or(|cached| cached.commands != commands);

        self.set(commands);

        changed
    }

    pub fn adopt(&mut self, commands: Vec<AgentCommand>) -> Listed {
        self.set(commands);

        self.listed(None)
    }

    pub fn set(&mut self, commands: Vec<AgentCommand>) {
        self.cached = Some(Cached {
            commands,
            fetched: Instant::now(),
            fetched_at: wall_clock_now(),
        });
        self.failure = None;
    }

    pub fn failed(&mut self, problem: String) -> Listed {
        self.failure = Some((Instant::now() + RETRY_DELAY, problem.clone()));

        self.listed(Some(problem))
    }

    fn listed(&self, problem: Option<String>) -> Listed {
        Listed {
            commands: self.cached.as_ref().map(|cached| cached.commands.clone()),
            fetched_at: self
                .cached
                .as_ref()
                .and_then(|cached| cached.fetched_at.clone()),
            problem,
        }
    }
}
