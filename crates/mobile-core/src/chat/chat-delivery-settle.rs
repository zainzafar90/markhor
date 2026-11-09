use std::sync::Arc;

use markhor_contract::command::CommandStatus;

use crate::cache::cache_outbox::{Phase, StoredSend};
use crate::chat::chat_project_bits::send_state;
use crate::ffi::ffi_records_chat::SendState;
use crate::session::session_core::Session;
use crate::wire::wire_result::Failure;

const REASON_CHARS: usize = 200;

fn rejection_reason(failure: &Failure) -> String {
    match failure {
        Failure::Rejected { error, .. } => error.message.chars().take(REASON_CHARS).collect(),
        _ => "The server refused it.".to_owned(),
    }
}

impl Session {
    /* only the record's owning delivery may delete it */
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

    /* refused: same id would be refused again */
    pub(crate) fn give_up_rejected(&self, record: &StoredSend, failure: &Failure) -> bool {
        let reason = rejection_reason(failure);

        match self
            .outbox
            .hold_rejected(&record.id(), record.attempt, &reason)
        {
            Ok(true) => {
                self.live_chats()
                    .iter()
                    .filter(|ctx| ctx.id == record.conversation_id)
                    .for_each(|ctx| ctx.pending_rejected(&record.id(), &reason));
                self.notify_unsent();

                true
            }
            Ok(false) => true,
            Err(error) => {
                tracing::warn!(class = error.class(), "could not update the outbox");

                false
            }
        }
    }

    /* check and hold share one lock */
    pub(crate) fn give_up_unless_woken(&self, record: &StoredSend) -> bool {
        let mut deliveries = self.deliveries();

        if deliveries.take_rewake(&record.conversation_id) {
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
                    self.notify_unsent();
                }

                true
            }
            Err(error) => {
                tracing::warn!(class = error.class(), "could not update the outbox");

                false
            }
        }
    }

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
