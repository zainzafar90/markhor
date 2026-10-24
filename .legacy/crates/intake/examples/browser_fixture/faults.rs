//! One-shot fault modes and the request log. A mode applies to the next
//! command POST through the proxy only; preflights and reads always pass.
//! The log records command IDs and outcomes, never headers or tokens.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

const LOG_LIMIT: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Forward and deliver normally.
    Pass,
    /// Forward; the server commits; close the connection without replying.
    DropAfterCommit,
    /// Forward and deliver, but only after a delay.
    SlowReply,
    /// Forward; hold the reply past the client's timeout, then close.
    StallThenDrop,
    /// Close the connection without forwarding; nothing reaches the server.
    DropBeforeForward,
    /// First store a different payload under the same command ID, then forward.
    Conflict,
    /// Send a distinct phone command at the same moment as this one.
    RacePhone,
}

#[derive(Clone, Debug, Serialize)]
pub struct Entry {
    pub at_ms: u128,
    pub mode: Mode,
    pub method: String,
    pub path: String,
    pub command_id: Option<String>,
    pub upstream_status: Option<u16>,
    pub replayed: Option<bool>,
    pub queue_position: Option<i64>,
    /// SHA-256 of the frozen receipt JSON only (not `replayed`/`status`), so
    /// a 201 and a later 200 replay can be shown to carry the same receipt.
    pub receipt_sha256: Option<String>,
    pub delivery: String,
    pub note: Option<String>,
}

impl Entry {
    pub fn new(mode: Mode, method: &str, path: &str, command_id: Option<String>) -> Self {
        Self {
            at_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis(),
            mode,
            method: method.to_owned(),
            path: path.to_owned(),
            command_id,
            upstream_status: None,
            replayed: None,
            queue_position: None,
            receipt_sha256: None,
            delivery: "delivered".into(),
            note: None,
        }
    }
}

#[derive(Default)]
struct Inner {
    armed: Option<Mode>,
    /// Simulated disconnection of the proxy port: every request is closed
    /// unanswered until reconnected. The control port stays reachable.
    link_down: bool,
    log: VecDeque<Entry>,
}

#[derive(Default)]
pub struct Faults {
    inner: Mutex<Inner>,
}

impl Faults {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn arm(&self, mode: Mode) {
        self.lock().armed = (mode != Mode::Pass).then_some(mode);
    }

    pub fn armed(&self) -> Mode {
        self.lock().armed.unwrap_or(Mode::Pass)
    }

    /// Consumes the armed mode for one command POST.
    pub fn take(&self) -> Mode {
        self.lock().armed.take().unwrap_or(Mode::Pass)
    }

    pub fn set_link_down(&self, down: bool) {
        self.lock().link_down = down;
    }

    pub fn link_down(&self) -> bool {
        self.lock().link_down
    }

    pub fn record(&self, entry: Entry) {
        let mut inner = self.lock();
        inner.log.push_back(entry);
        while inner.log.len() > LOG_LIMIT {
            inner.log.pop_front();
        }
    }

    pub fn snapshot(&self) -> (Mode, Vec<Entry>) {
        let inner = self.lock();
        (
            inner.armed.unwrap_or(Mode::Pass),
            inner.log.iter().rev().cloned().collect(),
        )
    }
}
