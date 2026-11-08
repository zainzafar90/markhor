use markhor_contract::adapter::AdapterEvent;

use crate::drive_state::Driver;

/* past this, stop reading pi's stdout */
const OUTBOX_LIMIT: usize = 256;

impl Driver {
    /* never awaits: cancellation must stay responsive */
    pub fn emit(&mut self, events: Vec<AdapterEvent>) {
        self.outbox.extend(events);
    }

    pub fn outbox_full(&self) -> bool {
        self.outbox.len() >= OUTBOX_LIMIT
    }

    /* false: the consumer closed */
    pub async fn flush(&mut self) -> bool {
        while let Some(event) = self.outbox.pop_front() {
            if self.events.send(event).await.is_err() {
                return false;
            }
        }

        true
    }
}
