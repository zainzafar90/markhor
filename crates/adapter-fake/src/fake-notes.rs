use std::sync::Mutex;

use markhor_contract::adapter::{AdapterNote, AdapterNotes};

use crate::fake_lock::lock;

/* tests send notes as a real adapter would */
#[derive(Default)]
pub struct FakeNotes {
    sender: Mutex<Option<AdapterNotes>>,
}

impl FakeNotes {
    pub(crate) fn attach(&self, notes: AdapterNotes) {
        *lock(&self.sender) = Some(notes);
    }

    /* false: nobody attached or listening */
    pub async fn send(&self, note: AdapterNote) -> bool {
        let sender = lock(&self.sender).clone();

        match sender {
            Some(sender) => sender.send(note).await.is_ok(),
            None => false,
        }
    }
}
