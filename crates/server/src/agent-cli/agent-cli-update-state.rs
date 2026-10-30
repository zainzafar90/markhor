use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use markhor_contract::agent_cli::{AgentUpdateView, UpdateOutcome};
use markhor_contract::harness::Harness;

use crate::agent_cli::run::Stream;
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
    /* process group and start marker, once running */
    owned: Option<(u32, String)>,
}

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
                owned: None,
            }),
        }
    }

    pub fn push(&self, stream: Stream, chunk: &[u8]) {
        lock(&self.state).tail.push(stream, chunk);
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

    pub fn own(&self, group: u32, marker: String) {
        lock(&self.state).owned = Some((group, marker));
    }

    pub fn owned(&self) -> Option<(u32, String)> {
        lock(&self.state).owned.clone()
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

    /* a refused start restores the old record */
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

    /* an updater a restart cut off: the result is not known */
    pub fn interrupted(&self, harness: Harness, at: String) {
        let run = Arc::new(Shared::new(None, at.clone()));

        run.finish(
            Finish {
                outcome: UpdateOutcome::Unknown,
                to_version: None,
                exit_code: None,
                last_line: Some(
                    "Markhor restarted during the update; Refresh to check.".to_owned(),
                ),
            },
            Some(at),
        );
        lock(&self.runs).insert(harness, run);
    }

    /* the old updater may still run: its agent stays closed until a restart confirms it gone */
    pub fn unconfirmed(&self, harness: Harness, at: String) {
        let run = Arc::new(Shared::new(None, at));

        lock(&run.state).last_line =
            Some("An older update may still be running. Restart Markhor to check.".to_owned());
        lock(&self.runs).insert(harness, run);
    }

    pub fn running_groups(&self) -> Vec<u32> {
        lock(&self.runs)
            .values()
            .filter(|run| run.is_running())
            .filter_map(|run| run.owned().map(|(group, _)| group))
            .collect()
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
