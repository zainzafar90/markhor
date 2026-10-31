use std::sync::Arc;

use markhor_contract::command::CommandStatus;

use crate::cache::cache_outbox::{Phase, StoredSend};
use crate::chat::chat_project_bits::send_state;
use crate::ffi::ffi_records_chat::SendState;
use crate::session::session_core::Session;

impl Session {
    /* only the delivery that still owns the record may delete it */
    pub(crate) fn acknowledged(
        self: &Arc<Self>,
        record: &StoredSend,
        status: CommandStatus,
    ) -> bool {
        match self
            .outbox
            .remove_if(&record.id(), Phase::Deliver, record.attempt)
        {
            Ok(true) => {
                self.set_pending(record, send_state(status));
                self.request_refresh(0);

                true
            }
            Ok(false) => {
                self.reload_chat(&record.conversation_id);

                true
            }
            Err(error) => {
                tracing::warn!(class = error.class(), "could not update the outbox");

                false
            }
        }
    }

    pub(crate) fn give_up(&self, record: &StoredSend) -> bool {
        let held = self.outbox.hold(&record.id(), Some(record.attempt));

        self.show_held(record, held)
    }

    /* a reconnect during the attempts earns one more round; the check and the hold share a lock */
    pub(crate) fn give_up_unless_woken(&self, record: &StoredSend) -> bool {
        let mut deliveries = self.deliveries();

        if deliveries.take_rewake() {
            return true;
        }

        #[cfg(test)]
        crate::chat::chat_delivery_probe::in_gap(self);

        let held = self.outbox.hold_unconfirmed(&record.id(), record.attempt);

        drop(deliveries);

        self.show_held(record, held)
    }

    fn show_held(
        &self,
        record: &StoredSend,
        held: Result<bool, crate::ffi::ffi_error::CoreError>,
    ) -> bool {
        match held {
            Ok(held) => {
                if held {
                    self.set_pending(record, SendState::Unconfirmed);

                    if record.create.is_some() {
                        self.notify_unsent();
                    }
                }

                true
            }
            Err(error) => {
                tracing::warn!(class = error.class(), "could not update the outbox");

                false
            }
        }
    }

    /* a sync shows the server holds these, so the phone stops keeping them */
    pub fn release_seen(&self, seen: &[String]) {
        if seen.is_empty() {
            return;
        }

        if let Err(error) = self.outbox.remove_seen(seen) {
            tracing::warn!(class = error.class(), "could not update the outbox");
        }
    }

    pub(crate) fn reload_chat(&self, chat: &str) {
        self.live_chats()
            .iter()
            .filter(|ctx| ctx.id == chat)
            .for_each(|ctx| ctx.reload());
    }
}
