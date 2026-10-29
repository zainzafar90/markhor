use std::sync::PoisonError;

use crate::cache::cache_outbox::{Bound, Disposition, OutboxStore, StoredSend};
use crate::ffi::ffi_error::CoreError;

/* decisions about a send, written in one step each */
impl OutboxStore {
    /* false: no such record. A record never goes back to Deliver. */
    pub fn set_disposition(
        &self,
        command_id: &str,
        disposition: Disposition,
        generation: u64,
    ) -> Result<bool, CoreError> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);

        if state.generation != generation {
            return Err(CoreError::Unpaired);
        }

        let mut next = self.items(&mut state)?.clone();
        let Some(found) = next
            .iter_mut()
            .find(|each| each.command.command_id.to_string() == command_id)
        else {
            return Ok(false);
        };

        found.disposition = disposition;
        self.publish(&mut state, next)?;

        Ok(true)
    }

    /* the record keeps its replacement link; a missing one is added */
    pub fn settle(&self, item: StoredSend, generation: u64) -> Result<(), CoreError> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);

        if state.generation != generation {
            return Err(CoreError::Unpaired);
        }

        let mut next = self.items(&mut state)?.clone();
        let id = item.command.command_id;

        match next.iter_mut().find(|each| each.command.command_id == id) {
            Some(found) => found.disposition = item.disposition,
            None => next.push(item),
        }

        self.publish(&mut state, next)
    }

    /* one write binds the original to its replacement; a second call reuses it */
    pub fn replace(
        &self,
        original: StoredSend,
        mut replacement: StoredSend,
        generation: u64,
    ) -> Result<Bound, CoreError> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);

        if state.generation != generation {
            return Err(CoreError::Unpaired);
        }

        let mut next = self.items(&mut state)?.clone();
        let id = original.command.command_id;
        let bound = next
            .iter()
            .find(|each| each.command.command_id == id)
            .and_then(|each| each.replaced_by);

        if let Some(existing) = bound {
            return Ok(Bound::Again(existing));
        }

        replacement.disposition = Disposition::Deliver;
        next.retain(|each| each.command.command_id != id);
        next.push(StoredSend {
            replaced_by: Some(replacement.command.command_id),
            ..original
        });
        next.push(replacement);
        self.publish(&mut state, next)?;

        Ok(Bound::New)
    }
}
