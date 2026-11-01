use crate::cache::cache_file::{read_json, remove, set_aside};
use crate::cache::cache_outbox::{FILE, OutboxStore, StoredSend};
use crate::ffi::ffi_error::CoreError;

const ASIDE: &str = "outbox.unreadable.json";

impl OutboxStore {
    /* a server's new address reaches its sends */
    pub fn rehome(&self, pairing_id: &str, origin: &str) -> Result<(), CoreError> {
        let mut state = self.lock();
        let mut next = self.items(&mut state)?.clone();
        let mut moved = false;

        for each in next.iter_mut() {
            if each.belongs_to(pairing_id) && each.origin != origin {
                origin.clone_into(&mut each.origin);
                moved = true;
            }
        }

        if moved {
            self.publish(&mut state, next)?;
        }

        Ok(())
    }

    pub fn wipe(&self) -> Result<(), CoreError> {
        let mut state = self.lock();

        state.generation += 1;
        state.open_for = None;
        state.items = Some(Vec::new());

        if self.dir.is_empty() {
            return Ok(());
        }

        remove(&self.dir, FILE)?;
        remove(&self.dir, ASIDE)
    }

    /* only unparseable files; read errors may pass */
    pub fn set_aside_unreadable(&self) -> Result<bool, CoreError> {
        let state = self.lock();

        if self.dir.is_empty() || state.items.is_some() {
            return Ok(false);
        }

        let unreadable = matches!(
            read_json::<Vec<StoredSend>>(&self.dir, FILE),
            Err(CoreError::Storage {
                transient: false,
                ..
            })
        );

        if unreadable {
            set_aside(&self.dir, FILE, ASIDE)?;
        }

        Ok(unreadable)
    }
}
