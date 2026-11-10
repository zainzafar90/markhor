use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use markhor_contract::agent_commands::AgentCommand;

use crate::chat::chat_suggest_mention::Entry;

/* chat, pairing, agent and folder */
pub type Key = (String, u64, String);

const FRESH: Duration = Duration::from_secs(30);

/* one slot: the chat in use */
pub struct Slot<T> {
    inner: Mutex<Option<Held<T>>>,
}

struct Held<T> {
    key: Key,
    at: Instant,
    value: Arc<T>,
}

impl<T> Slot<T> {
    pub const fn new() -> Self {
        Self {
            inner: Mutex::new(None),
        }
    }

    pub fn get(&self, key: &Key) -> Option<Arc<T>> {
        let held = self.inner.lock().unwrap_or_else(PoisonError::into_inner);

        held.as_ref()
            .filter(|each| &each.key == key && each.at.elapsed() < FRESH)
            .map(|each| Arc::clone(&each.value))
    }

    pub fn put(&self, key: Key, value: Arc<T>) {
        *self.inner.lock().unwrap_or_else(PoisonError::into_inner) = Some(Held {
            key,
            at: Instant::now(),
            value,
        });
    }
}

pub static COMMANDS: Slot<Option<Vec<AgentCommand>>> = Slot::new();
pub static FILES: Slot<(Vec<Entry>, bool)> = Slot::new();

#[cfg(test)]
#[path = "chat-suggest-cache-tests.rs"]
mod tests;
