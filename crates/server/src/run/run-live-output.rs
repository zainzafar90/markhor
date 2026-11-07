use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use markhor_contract::ids::RunId;
use markhor_contract::live_output::LiveOutput;
use tokio::sync::broadcast;

pub const TAIL_BYTES: usize = 64 * 1024;
pub const TAIL_LINES: usize = 200;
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

/* running tools' tails; the journaled result replaces them */
pub struct LiveOutputs {
    tails: Mutex<HashMap<(RunId, String), String>>,
    frames: broadcast::Sender<LiveOutput>,
}

impl Default for LiveOutputs {
    fn default() -> Self {
        Self {
            tails: Mutex::default(),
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
        {
            let mut tails = locked(&self.tails);
            let tail = tails.entry((run_id, tool_id.clone())).or_default();

            tail.push_str(&delta);

            let drop_to = tail.len() - capped(tail).len();

            tail.drain(..drop_to);
        }

        /* no viewer is fine */
        let _ = self.frames.send(LiveOutput {
            run_id,
            tool_id,
            text: delta,
        });
    }

    pub fn finish(&self, run_id: RunId, tool_id: &str) {
        locked(&self.tails).remove(&(run_id, tool_id.to_owned()));
    }

    pub fn finish_run(&self, run_id: RunId) {
        locked(&self.tails).retain(|(run, _), _| *run != run_id);
    }

    /* what a viewer joining mid-run missed */
    pub fn snapshot(&self) -> Vec<LiveOutput> {
        locked(&self.tails)
            .iter()
            .map(|((run_id, tool_id), text)| LiveOutput {
                run_id: *run_id,
                tool_id: tool_id.clone(),
                text: text.clone(),
            })
            .collect()
    }

    pub fn subscribe(&self) -> broadcast::Receiver<LiveOutput> {
        self.frames.subscribe()
    }
}

#[cfg(test)]
#[path = "run-live-output-tests.rs"]
mod tests;
