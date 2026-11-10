use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use markhor_contract::clone_progress::CloneProgress;
use markhor_contract::ids::RunId;
use markhor_contract::live_output::LiveOutput;
use tokio::sync::broadcast;

use crate::run::live_tail::Tail;
pub use crate::run::live_text::TOTAL_BYTES;

const FRAME_BACKLOG: usize = 256;

type Key = (RunId, String);

#[derive(Default)]
struct State {
    tails: HashMap<Key, Tail>,
    clock: u64,
}

impl State {
    /* the longest-quiet tails give way first */
    fn enforce_budget(&mut self) {
        while self.tails.values().map(Tail::size).sum::<usize>() > TOTAL_BYTES {
            let oldest = self
                .tails
                .iter()
                .filter(|(_, tail)| tail.size() > 0)
                .min_by_key(|(_, tail)| tail.touched)
                .map(|(key, _)| key.clone());

            match oldest {
                Some(key) => self.tails.remove(&key),
                None => return,
            };
        }
    }
}

/* running tools' tails; the journaled result replaces them */
pub struct LiveOutputs {
    state: Mutex<State>,
    frames: broadcast::Sender<LiveOutput>,
    clones: broadcast::Sender<CloneProgress>,
}

impl Default for LiveOutputs {
    fn default() -> Self {
        Self {
            state: Mutex::default(),
            frames: broadcast::channel(FRAME_BACKLOG).0,
            clones: broadcast::channel(FRAME_BACKLOG).0,
        }
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl LiveOutputs {
    pub fn push(&self, run_id: RunId, tool_id: String, delta: String) {
        self.apply(run_id, tool_id, delta, false);
    }

    /* snapshot of all output so far */
    pub fn replace(&self, run_id: RunId, tool_id: String, snapshot: String) {
        self.apply(run_id, tool_id, snapshot, true);
    }

    fn apply(&self, run_id: RunId, tool_id: String, delta: String, replace: bool) {
        let mut state = locked(&self.state);

        state.clock += 1;

        let clock = state.clock;
        let tail = state.tails.entry((run_id, tool_id.clone())).or_default();
        let had_text = !tail.text.is_empty();

        tail.touched = clock;

        if replace {
            tail.text.clear();
            tail.pending.clear();
        }

        let lines = tail.take_lines(&delta);

        if lines.is_empty() && !(replace && had_text) {
            return;
        }

        tail.append(&lines);
        state.enforce_budget();

        /* under lock: joiners see each line once */
        let _ = self.frames.send(LiveOutput {
            run_id,
            tool_id,
            text: lines,
            replace,
        });
    }

    /* no listener is fine: the clone goes on */
    pub fn clone_progress(&self, progress: CloneProgress) {
        let _ = self.clones.send(progress);
    }

    pub fn subscribe_clones(&self) -> broadcast::Receiver<CloneProgress> {
        self.clones.subscribe()
    }

    pub fn finish(&self, run_id: RunId, tool_id: &str) {
        locked(&self.state)
            .tails
            .remove(&(run_id, tool_id.to_owned()));
    }

    pub fn finish_run(&self, run_id: RunId) {
        locked(&self.state)
            .tails
            .retain(|(run, _), _| *run != run_id);
    }

    #[cfg(test)]
    pub fn snapshot(&self) -> Vec<LiveOutput> {
        snapshot_of(&locked(&self.state))
    }

    #[cfg(test)]
    pub fn subscribe(&self) -> broadcast::Receiver<LiveOutput> {
        self.frames.subscribe()
    }

    /* atomic: no push lands between the two */
    pub fn join(&self) -> (broadcast::Receiver<LiveOutput>, Vec<LiveOutput>) {
        let state = locked(&self.state);

        (self.frames.subscribe(), snapshot_of(&state))
    }
}

fn snapshot_of(state: &State) -> Vec<LiveOutput> {
    state
        .tails
        .iter()
        .filter(|(_, tail)| !tail.text.is_empty())
        .map(|((run_id, tool_id), tail)| LiveOutput {
            run_id: *run_id,
            tool_id: tool_id.clone(),
            text: tail.text.clone(),
            replace: false,
        })
        .collect()
}

#[cfg(test)]
#[path = "run-live-output-tests.rs"]
mod tests;
