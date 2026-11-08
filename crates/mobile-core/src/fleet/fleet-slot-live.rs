use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_records::ConnectionState;
use crate::fleet::fleet_core::Fleet;
use crate::fleet::fleet_slot::{PRIMARY, SlotRecord, write_record};
use crate::session::session_pairing_fence::SavedPairing;
use crate::session::session_shared_lock::shared_lock;

/* ponytail: idle slots keep two threads */
pub(crate) struct Slot {
    pub id: String,
    pub dir: String,
    pub client: Arc<MarkhorClient>,
    pub record: Mutex<SlotRecord>,
    pub paired: AtomicBool,
    /* lost this run; screens may name it */
    pub retired: AtomicBool,
}

impl Slot {
    pub fn is_paired(&self) -> bool {
        self.paired.load(Ordering::SeqCst)
    }

    /* read fresh; the flag can be stale */
    pub fn occupied(&self) -> bool {
        match self.client.session.saved_state() {
            SavedPairing::Found(_) | SavedPairing::Busy => true,
            SavedPairing::Missing | SavedPairing::Unreadable => false,
        }
    }

    pub fn record(&self) -> SlotRecord {
        self.record
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /* disk and memory change under one lock */
    pub fn save_record(&self, record: SlotRecord) {
        let mut held = self.record.lock().unwrap_or_else(PoisonError::into_inner);

        keep_on_disk(&self.dir, &record);
        *held = record;
    }

    pub fn connection(&self) -> ConnectionState {
        self.client.connection_state()
    }
}

/* demo slots have no folder */
pub(crate) fn keep_on_disk(dir: &str, record: &SlotRecord) {
    if dir.is_empty() {
        return;
    }

    let gate = shared_lock(dir, "record");
    let _gate = gate.lock().unwrap_or_else(PoisonError::into_inner);

    if let Err(error) = write_record(dir, record) {
        tracing::warn!(class = error.class(), "could not save a server record");
    }
}

impl Fleet {
    /* foreground only; a background fleet never deletes */
    pub fn prune_empty_slots(&self) {
        for slot in self.all().iter().filter(|slot| slot.id != PRIMARY) {
            self.discard(slot);
        }
    }

    /* handles in flight keep the runtime until they finish */
    pub(crate) fn retire(&self, slot: &Slot) {
        let lost = slot.retired.load(Ordering::SeqCst);
        let empty = matches!(slot.client.session.saved_state(), SavedPairing::Missing);

        if lost && empty && slot.id != PRIMARY {
            self.lock_slots().retain(|each| each.id != slot.id);
        }
    }

    /* vault first; a failure retries next launch */
    pub(crate) fn discard(&self, slot: &Slot) {
        let session = &slot.client.session;

        if !matches!(session.saved_state(), SavedPairing::Missing) || session.wipe_owed() {
            return;
        }

        if let Err(error) = session.vault.as_ref().map_or(Ok(()), |each| each.clear()) {
            tracing::warn!(?error, "could not clear an empty server's vault entry");

            return;
        }

        self.lock_slots().retain(|each| each.id != slot.id);

        if let Err(error) = std::fs::remove_dir_all(&slot.dir) {
            tracing::warn!(kind = %error.kind(), "could not remove an empty server folder");
        }
    }
}
