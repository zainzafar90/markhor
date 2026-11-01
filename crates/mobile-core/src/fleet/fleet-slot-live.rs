use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_records::ConnectionState;
use crate::fleet::fleet_slot::{SlotRecord, write_record};
use crate::session::session_shared_lock::shared_lock;

/* ponytail: empty slots keep two idle threads, drop them if servers churn */
pub(crate) struct Slot {
    pub id: String,
    pub dir: String,
    pub client: Arc<MarkhorClient>,
    pub record: Mutex<SlotRecord>,
    pub paired: AtomicBool,
    /* lost this run; open screens may still name it */
    pub retired: AtomicBool,
}

impl Slot {
    pub fn is_paired(&self) -> bool {
        self.paired.load(Ordering::SeqCst)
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
