use std::sync::Arc;

use crate::ffi::ffi_error::CoreError;
use crate::fleet::fleet_core::{Fleet, Slot};
use crate::fleet::fleet_slot::PRIMARY;
use crate::session::session_pairing::storage;

impl Fleet {
    pub(crate) fn unreadable_slots(&self) -> Vec<Arc<Slot>> {
        self.all()
            .into_iter()
            .filter(|slot| slot.id != PRIMARY && slot.client.session.is_unreadable())
            .collect()
    }

    /* vault first; a left-over folder is pruned next launch */
    pub(crate) fn clear_unreadable(&self) -> Result<usize, CoreError> {
        let mut cleared = 0;

        for slot in self.unreadable_slots() {
            let session = &slot.client.session;
            let _pairing = session.pairing_lock();

            if !session.is_unreadable() {
                continue;
            }

            if let Some(vault) = &session.vault {
                vault.clear().map_err(storage)?;
            }

            self.lock_slots().retain(|each| each.id != slot.id);
            cleared += 1;

            std::fs::remove_dir_all(&slot.dir).map_err(|error| CoreError::Storage {
                transient: true,
                reason: format!("Could not remove a server folder: {}", error.kind()),
            })?;
        }

        Ok(cleared)
    }
}
