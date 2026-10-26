use std::collections::HashMap;
use std::future::Future;
use std::hash::Hash;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use zenro_contract::pull_request_facts::PrFailure;

type Held<V> = Option<(Instant, Arc<V>)>;
type Slots<K, V> = HashMap<K, (Instant, Arc<Slot<V>>)>;

struct Slot<V> {
    gate: tokio::sync::Mutex<Held<V>>,
}

pub struct TtlCache<K, V> {
    capacity: usize,
    slots: Mutex<Slots<K, V>>,
}

impl<K: Hash + Eq + Clone, V> TtlCache<K, V> {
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

        if let Some((at, value)) = held.as_ref() {
            let joined = *at >= asked;
            let fresh = !force && at.elapsed() < ttl(value);

            if joined || fresh {
                return Ok(value.clone());
            }
        }

        let value = Arc::new(load().await?);

        *held = Some((Instant::now(), value.clone()));

        Ok(value)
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
            return Arc::new(Slot {
                gate: tokio::sync::Mutex::new(None),
            });
        };
        let now = Instant::now();

        if let Some((touched, slot)) = slots.get_mut(&key) {
            *touched = now;

            return slot.clone();
        }

        if slots.len() >= self.capacity {
            evict_oldest(&mut slots);
        }

        let slot = Arc::new(Slot {
            gate: tokio::sync::Mutex::new(None),
        });

        slots.insert(key, (now, slot.clone()));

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
