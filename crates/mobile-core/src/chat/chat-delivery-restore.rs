use std::sync::Arc;

use crate::cache::cache_outbox::StoredSend;
use crate::ffi::ffi_records_chat::SendState;
use crate::session::session_core::Session;

impl Session {
    /* sends saved before a kill, or left unconfirmed, go again with the same command id */
    pub fn restore_outbox(self: &Arc<Self>) {
        self.retry_resolutions();

        let (origin, pairing_gen) = {
            let state = self.lock();

            (
                state.pairing.as_ref().map(|pairing| pairing.origin.clone()),
                state.pairing_gen,
            )
        };
        let Some(origin) = origin else {
            return;
        };

        match self.outbox.pending(&origin) {
            Ok(items) => items
                .into_iter()
                .filter(|item| {
                    !self
                        .deliveries()
                        .reconnect(&item.command.command_id.to_string())
                })
                .for_each(|item| {
                    self.resume_row(&item);
                    self.run_outbox_item(item, pairing_gen);
                }),
            Err(error) => tracing::warn!(class = error.class(), "could not read the outbox"),
        }
    }

    fn resume_row(&self, item: &StoredSend) {
        let id = item.command.command_id.to_string();

        self.live_chats()
            .iter()
            .filter(|ctx| ctx.id == item.conversation_id)
            .for_each(|ctx| {
                ctx.move_pending(&id, Some(SendState::Unconfirmed), SendState::Sending)
            });
    }
}
