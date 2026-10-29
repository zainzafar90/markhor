use std::collections::HashMap;
use std::future::Future;
use std::hash::Hash;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use zenro_contract::pull_request_facts::{PrFailure, PrFailureClass};

use crate::pull_request::cache_bytes::fits;

const RATE_COOLDOWN: Duration = Duration::from_secs(60);

type Slots<K, V> = HashMap<K, (Instant, Arc<Slot<V>>)>;

/* the last value, and the last failure waiters may share */
struct Held<V> {
    value: Option<(Instant, Arc<V>)>,
    failure: Option<(Instant, PrFailure)>,
}

struct Slot<V> {
    gate: tokio::sync::Mutex<Held<V>>,
}

impl<V> Slot<V> {
    fn empty() -> Arc<Self> {
        Arc::new(Self {
            gate: tokio::sync::Mutex::new(Held {
                value: None,
                failure: None,
            }),
        })
    }
}

pub struct TtlCache<K, V> {
    capacity: usize,
    slots: Mutex<Slots<K, V>>,
}

impl<K: Hash + Eq + Clone, V: serde::Serialize> TtlCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            slots: Mutex::new(HashMap::new()),
        }
    }

    /* force still joins reads started after the ask */
    pub async fn get<F, Fut>(
        &self,
        key: K,
        force: bool,
        ttl: impl Fn(&V) -> Duration,
        load: F,
    ) -> Result<Arc<V>, PrFailure>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<V, PrFailure>>,
    {
        let asked = Instant::now();
        let slot = self.slot(key);
        let mut held = slot.gate.lock().await;

        if let Some((_, failure)) = held.failure.as_ref().filter(|(at, failure)| {
            failure.class == PrFailureClass::GhRateLimited && at.elapsed() < RATE_COOLDOWN
        }) {
            return Err(failure.clone());
        }

        if let Some((at, value)) = held.value.as_ref() {
            let joined = *at >= asked;
            let fresh = !force && at.elapsed() < ttl(value);

            if joined || fresh {
                return Ok(value.clone());
            }
        }

        if let Some((at, failure)) = held.failure.as_ref().filter(|(at, _)| *at >= asked) {
            tracing::debug!(age_ms = at.elapsed().as_millis(), "shared a failed pr read");

            return Err(failure.clone());
        }

        match load().await {
            Ok(value) => {
                let keep = fits(&value, self.capacity);
                let value = Arc::new(value);

                held.value = keep.then(|| (Instant::now(), value.clone()));
                held.failure = None;

                Ok(value)
            }
            Err(failure) => {
                held.failure = Some((Instant::now(), failure.clone()));

                Err(failure)
            }
        }
    }

    /* a read in flight finishes into a slot nobody reuses */
    pub fn forget(&self, key: &K) {
        if let Ok(mut slots) = self.slots.lock() {
            slots.remove(key);
        }
    }

    pub fn clear(&self) {
        if let Ok(mut slots) = self.slots.lock() {
            slots.clear();
        }
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.slots.lock().map_or(0, |slots| slots.len())
    }

    fn slot(&self, key: K) -> Arc<Slot<V>> {
        let Ok(mut slots) = self.slots.lock() else {
            return Slot::empty();
        };
        let now = Instant::now();

        if let Some((touched, slot)) = slots.get_mut(&key) {
            *touched = now;

            return slot.clone();
        }

        if slots.len() >= self.capacity {
            evict_oldest(&mut slots);
        }

        let slot = Slot::empty();

        /* all slots busy: read without keeping */
        if slots.len() < self.capacity {
            slots.insert(key, (now, slot.clone()));
        }

        slot
    }
}

/* never evict a slot being read */
fn evict_oldest<K: Hash + Eq + Clone, V>(slots: &mut Slots<K, V>) {
    let oldest = slots
        .iter()
        .filter(|(_, (_, slot))| Arc::strong_count(slot) == 1)
        .min_by_key(|(_, (touched, _))| *touched)
        .map(|(key, _)| key.clone());

    if let Some(key) = oldest {
        slots.remove(&key);
    }
}

#[cfg(test)]
#[path = "pull-request-cache-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "pull-request-rate-cache-tests.rs"]
mod rate_tests;

#[cfg(test)]
#[path = "pull-request-byte-cache-tests.rs"]
mod byte_tests;
