use std::sync::{Mutex, PoisonError};

use crate::cache::cache_file::{read_json, remove, write_json};
pub use crate::cache::cache_outbox_record::{Phase, StoredFile, StoredSend};
use crate::ffi::ffi_error::CoreError;

const FILE: &str = "outbox.json";
const MAX_UNACKED: usize = 200;

#[derive(Default)]
pub(crate) struct State {
    pub(crate) items: Option<Vec<StoredSend>>,
    pub(crate) generation: u64,
    pub(crate) attempts: u64,
    /* sends are admitted only for this pairing; none while a claim runs */
    pub(crate) open_for: Option<String>,
}

pub struct OutboxStore {
    dir: String,
    pub(crate) state: Mutex<State>,
}

impl OutboxStore {
    pub fn new(dir: String) -> Self {
        Self {
            dir,
            state: Mutex::default(),
        }
    }

    pub(crate) fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn items<'a>(
        &self,
        state: &'a mut State,
    ) -> Result<&'a mut Vec<StoredSend>, CoreError> {
        if state.items.is_none() && !self.dir.is_empty() {
            let saved: Vec<StoredSend> = read_json(&self.dir, FILE)?.unwrap_or_default();

            /* tokens restart above every saved record's */
            state.attempts = saved
                .iter()
                .map(|each| each.attempt)
                .fold(state.attempts, u64::max);
            state.items = Some(saved);
        }

        Ok(state.items.get_or_insert_with(Vec::new))
    }

    fn save(&self, items: &[StoredSend]) -> Result<(), CoreError> {
        if self.dir.is_empty() {
            return Ok(());
        }

        write_json(&self.dir, FILE, &items)
    }

    /* disk first: a failed write leaves memory as it was */
    pub(crate) fn publish(
        &self,
        state: &mut State,
        next: Vec<StoredSend>,
    ) -> Result<(), CoreError> {
        self.save(&next)?;
        state.items = Some(next);

        Ok(())
    }

    /* tests only: read the file again on the next use */
    #[cfg(test)]
    pub(crate) fn forget_cache(&self) {
        self.lock().items = None;
    }

    pub fn generation(&self) -> u64 {
        self.lock().generation
    }

    /* the admission generation and the pairing it admits, read as one value */
    pub fn admission(&self) -> Result<(u64, String), CoreError> {
        let state = self.lock();

        state
            .open_for
            .clone()
            .map(|pairing_id| (state.generation, pairing_id))
            .ok_or(CoreError::Unpaired)
    }

    /* a claim, unpair or wipe: sends already read an admission are refused */
    pub fn close(&self) {
        let mut state = self.lock();

        state.generation += 1;
        state.open_for = None;
    }

    pub fn open_for(&self, pairing_id: &str) {
        let mut state = self.lock();

        state.generation += 1;
        state.open_for = Some(pairing_id.to_owned());
    }

    /* false: the id is already held, so nothing changed */
    pub fn add(&self, mut item: StoredSend, generation: u64) -> Result<bool, CoreError> {
        let mut state = self.lock();

        if state.generation != generation {
            return Err(CoreError::Unpaired);
        }

        let mut next = self.items(&mut state)?.clone();

        if next.iter().any(|each| each.id() == item.id()) {
            return Ok(false);
        }

        if next.len() >= MAX_UNACKED {
            return Err(CoreError::invalid(
                "Too many messages are waiting to send. Wait for them or discard some.",
            ));
        }

        state.attempts += 1;
        item.attempt = state.attempts;
        item.admitted = state.generation;
        next.push(item);
        self.publish(&mut state, next)?;

        Ok(true)
    }

    /* the attempt token the record was saved under */
    pub fn attempt_of(&self, id: &str) -> Option<u64> {
        let mut state = self.lock();

        self.items(&mut state)
            .ok()?
            .iter()
            .find(|each| each.id() == id)
            .map(|each| each.attempt)
    }

    pub fn pending(&self, origin: &str) -> Result<Vec<StoredSend>, CoreError> {
        let mut state = self.lock();

        Ok(self
            .items(&mut state)?
            .iter()
            .filter(|each| each.origin == origin)
            .cloned()
            .collect())
    }

    /* what the rows show: this pairing's records */
    pub fn shown(&self, origin: &str, pairing_id: &str) -> Result<Vec<StoredSend>, CoreError> {
        Ok(self
            .pending(origin)?
            .into_iter()
            .filter(|each| each.belongs_to(pairing_id))
            .collect())
    }

    /* a same-origin re-pair: every record waits for the user, under the same pairing id */
    pub fn hold_all(&self) -> Result<(), CoreError> {
        let mut state = self.lock();
        let mut next = self.items(&mut state)?.clone();

        next.iter_mut().for_each(|each| {
            each.phase = Phase::Held;
            each.stalled = false;
        });

        self.publish(&mut state, next)
    }

    pub fn wipe(&self) -> Result<(), CoreError> {
        let mut state = self.lock();

        state.generation += 1;
        state.open_for = None;
        state.items = Some(Vec::new());

        if self.dir.is_empty() {
            return Ok(());
        }

        remove(&self.dir, FILE)
    }
}

#[cfg(test)]
#[path = "cache-outbox-tests.rs"]
mod tests;
