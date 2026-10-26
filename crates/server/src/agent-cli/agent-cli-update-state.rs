use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use zenro_contract::agent_cli::{AgentUpdateView, UpdateOutcome};
use zenro_contract::harness::Harness;

use crate::agent_cli::update_outcome::Finish;
use crate::agent_cli::update_tail::Tail;
use crate::sync::poison_lock::lock;

struct State {
    outcome: UpdateOutcome,
    from_version: Option<String>,
    to_version: Option<String>,
    exit_code: Option<i32>,
    last_line: Option<String>,
    tail: Tail,
    started_at: String,
    ended_at: Option<String>,
}

/* one update's live record, written by its task, read by the page */
pub struct Shared {
    state: Mutex<State>,
}

impl Shared {
    fn new(from_version: Option<String>, started_at: String) -> Self {
        Self {
            state: Mutex::new(State {
                outcome: UpdateOutcome::Running,
                from_version,
                to_version: None,
                exit_code: None,
                last_line: None,
                tail: Tail::default(),
                started_at,
                ended_at: None,
            }),
        }
    }

    pub fn push(&self, chunk: &[u8]) {
        lock(&self.state).tail.push(chunk);
    }

    pub fn tail_last_line(&self) -> Option<String> {
        lock(&self.state).tail.last_line()
    }

    pub fn finish(&self, done: Finish, ended_at: Option<String>) {
        let mut state = lock(&self.state);

        state.outcome = done.outcome;
        state.to_version = done.to_version;
        state.exit_code = done.exit_code;
        state.last_line = done.last_line;
        state.ended_at = ended_at;
    }

    pub fn is_running(&self) -> bool {
        lock(&self.state).outcome == UpdateOutcome::Running
    }

    pub fn view(&self) -> AgentUpdateView {
        let state = lock(&self.state);

        AgentUpdateView {
            outcome: state.outcome,
            from_version: state.from_version.clone(),
            to_version: state.to_version.clone(),
            exit_code: state.exit_code,
            last_line: state.last_line.clone(),
            output: state.tail.text(),
            started_at: state.started_at.clone(),
            ended_at: state.ended_at.clone(),
        }
    }
}

pub enum Begin {
    Started {
        run: Arc<Shared>,
        previous: Option<Arc<Shared>>,
    },
    Already(Arc<Shared>),
}

/* the last update per agent; a running one holds that agent's queue */
#[derive(Default)]
pub struct Updates {
    runs: Mutex<HashMap<Harness, Arc<Shared>>>,
}

impl Updates {
    pub fn begin(&self, harness: Harness, from: Option<String>, started_at: String) -> Begin {
        let mut runs = lock(&self.runs);

        if let Some(live) = runs.get(&harness).filter(|run| run.is_running()) {
            return Begin::Already(live.clone());
        }

        let run = Arc::new(Shared::new(from, started_at));
        let previous = runs.insert(harness, run.clone());

        Begin::Started { run, previous }
    }

    /* an attempt that was refused leaves the old record as it was */
    pub fn cancel(&self, harness: Harness, previous: Option<Arc<Shared>>) {
        let mut runs = lock(&self.runs);

        match previous {
            Some(old) => runs.insert(harness, old),
            None => runs.remove(&harness),
        };
    }

    pub fn view(&self, harness: Harness) -> Option<AgentUpdateView> {
        lock(&self.runs).get(&harness).map(|run| run.view())
    }

    pub fn running(&self) -> Vec<Harness> {
        lock(&self.runs)
            .iter()
            .filter(|(_, run)| run.is_running())
            .map(|(harness, _)| *harness)
            .collect()
    }
}

#[cfg(test)]
#[path = "agent-cli-update-state-tests.rs"]
mod tests;
