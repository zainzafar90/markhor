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
    /* one fetch at a time; waiters then hit the cache */
    gate: tokio::sync::Mutex<()>,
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
            gate: tokio::sync::Mutex::const_new(()),
        }
    }

    pub fn get(&self, key: &Key) -> Option<Arc<T>> {
        let held = self.inner.lock().unwrap_or_else(PoisonError::into_inner);

        held.as_ref()
            .filter(|each| &each.key == key && each.at.elapsed() < FRESH)
            .map(|each| Arc::clone(&each.value))
    }

    /* caches only if the key is still current after the fetch */
    pub async fn load<E, F>(
        &self,
        now: impl Fn() -> Key,
        fetch: impl FnOnce() -> F,
    ) -> Result<Arc<T>, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
    {
        let key = now();

        if let Some(held) = self.get(&key) {
            return Ok(held);
        }

        let _turn = self.gate.lock().await;

        if let Some(held) = self.get(&key) {
            return Ok(held);
        }

        let held = Arc::new(fetch().await?);

        if now() == key {
            self.put(key, Arc::clone(&held));
        }

        Ok(held)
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
