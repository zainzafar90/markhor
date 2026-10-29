use std::sync::{Mutex, PoisonError};

use crate::cache::cache_file::{read_json, remove, write_json};
use crate::cache::cache_outbox_record::trim;
pub use crate::cache::cache_outbox_record::{Bound, Disposition, StoredSend};
use crate::ffi::ffi_error::CoreError;

const FILE: &str = "outbox.json";

#[derive(Default)]
pub(crate) struct State {
    pub(crate) items: Option<Vec<StoredSend>>,
    pub(crate) generation: u64,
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

    pub(crate) fn items<'a>(
        &self,
        state: &'a mut State,
    ) -> Result<&'a mut Vec<StoredSend>, CoreError> {
        if state.items.is_none() && !self.dir.is_empty() {
            state.items = Some(read_json(&self.dir, FILE)?.unwrap_or_default());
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
        mut next: Vec<StoredSend>,
    ) -> Result<(), CoreError> {
        trim(&mut next);
        self.save(&next)?;
        state.items = Some(next);

        Ok(())
    }

    pub fn generation(&self) -> u64 {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .generation
    }

    pub fn add(&self, item: StoredSend, generation: u64) -> Result<(), CoreError> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);

        if state.generation != generation {
            return Err(CoreError::Unpaired);
        }

        let mut next = self.items(&mut state)?.clone();

        next.retain(|each| each.command.command_id != item.command.command_id);
        next.push(item);
        self.publish(&mut state, next)
    }

    pub fn remove(&self, command_id: &str) -> Result<(), CoreError> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = self.items(&mut state)?.clone();
        let before = next.len();

        next.retain(|each| each.command.command_id.to_string() != command_id);

        if next.len() == before {
            return Ok(());
        }

        self.publish(&mut state, next)
    }

    fn of_origin(&self, origin: &str, deliver: bool) -> Result<Vec<StoredSend>, CoreError> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);

        Ok(self
            .items(&mut state)?
            .iter()
            .filter(|each| each.origin == origin)
            .filter(|each| (each.disposition == Disposition::Deliver) == deliver)
            .cloned()
            .collect())
    }

    /* the sends still to be delivered */
    pub fn pending(&self, origin: &str) -> Result<Vec<StoredSend>, CoreError> {
        self.of_origin(origin, true)
    }

    /* decisions kept as records: never sent, shown as what they were */
    pub fn records(&self, origin: &str) -> Result<Vec<StoredSend>, CoreError> {
        self.of_origin(origin, false)
    }

    pub fn deliverable(&self, command_id: &str) -> bool {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);

        self.items(&mut state).is_ok_and(|items| {
            items.iter().any(|each| {
                each.command.command_id.to_string() == command_id
                    && each.disposition == Disposition::Deliver
            })
        })
    }

    pub fn wipe(&self) -> Result<(), CoreError> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);

        state.generation += 1;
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
