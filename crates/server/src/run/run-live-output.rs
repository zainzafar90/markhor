use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use markhor_contract::ids::RunId;
use markhor_contract::live_output::LiveOutput;
use markhor_contract::stderr_redact::redact_line;
use tokio::sync::broadcast;

pub const TAIL_BYTES: usize = 64 * 1024;
pub const TAIL_LINES: usize = 200;
/* all running tools together */
pub const TOTAL_BYTES: usize = 8 * 1024 * 1024;
const FRAME_BACKLOG: usize = 256;

/* last lines within both limits */
pub fn capped(text: &str) -> &str {
    let by_lines = match text.match_indices('\n').rev().nth(TAIL_LINES) {
        Some((at, _)) => &text[at + 1..],
        None => text,
    };

    if by_lines.len() <= TAIL_BYTES {
        return by_lines;
    }

    let mut start = by_lines.len() - TAIL_BYTES;

    while !by_lines.is_char_boundary(start) {
        start += 1;
    }

    &by_lines[start..]
}

/* half a line may hide its key */
fn capped_lines(text: &str) -> &str {
    let kept = capped(text);
    let cut_at = text.len() - kept.len();

    if cut_at == 0 || text.as_bytes()[cut_at - 1] == b'\n' {
        return kept;
    }

    kept.find('\n').map_or("", |end| &kept[end + 1..])
}

fn masked(lines: &str) -> String {
    lines
        .split_inclusive('\n')
        .map(|line| match line.strip_suffix('\n') {
            Some(body) => redact_line(body) + "\n",
            None => redact_line(line),
        })
        .collect()
}

#[derive(Default)]
struct Tail {
    /* masked complete lines */
    text: String,
    /* unfinished last line, held back */
    pending: String,
    touched: u64,
}

impl Tail {
    fn size(&self) -> usize {
        self.text.len() + self.pending.len()
    }

    /* masked, capped complete lines of this delta */
    fn take_lines(&mut self, delta: &str) -> String {
        let mut start = delta.len().saturating_sub(TAIL_BYTES);

        while !delta.is_char_boundary(start) {
            start += 1;
        }

        let joined = if start > 0 {
            self.pending = String::new();
            let cut = &delta[start..];

            cut.find('\n').map_or("", |end| &cut[end + 1..]).to_owned()
        } else {
            std::mem::take(&mut self.pending) + delta
        };

        let Some(last) = joined.rfind('\n') else {
            self.hold(&joined);
            return String::new();
        };

        self.hold(&joined[last + 1..]);

        masked(capped_lines(&joined[..=last]))
    }

    fn hold(&mut self, rest: &str) {
        self.pending = if rest.len() <= TAIL_BYTES {
            rest.to_owned()
        } else {
            String::new()
        };
    }

    fn append(&mut self, lines: &str) {
        self.text.push_str(lines);

        let drop_to = self.text.len() - capped_lines(&self.text).len();

        self.text.drain(..drop_to);
        self.text.shrink_to(2 * TAIL_BYTES);
    }
}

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
}

impl Default for LiveOutputs {
    fn default() -> Self {
        Self {
            state: Mutex::default(),
            frames: broadcast::channel(FRAME_BACKLOG).0,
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
        let mut state = locked(&self.state);

        state.clock += 1;

        let clock = state.clock;
        let tail = state.tails.entry((run_id, tool_id.clone())).or_default();

        tail.touched = clock;

        let lines = tail.take_lines(&delta);

        if lines.is_empty() {
            return;
        }

        tail.append(&lines);
        state.enforce_budget();

        /* under lock: joiners see each line once */
        let _ = self.frames.send(LiveOutput {
            run_id,
            tool_id,
            text: lines,
        });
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
        })
        .collect()
}

#[cfg(test)]
#[path = "run-live-output-tests.rs"]
mod tests;
