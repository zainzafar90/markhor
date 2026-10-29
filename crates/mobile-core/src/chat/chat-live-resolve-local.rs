use std::sync::Arc;

use zenro_contract::command::SubmitCommand;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live::reproject;
use crate::chat::chat_live_resolve::invalid;
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;

impl ChatCtx {
    pub fn resolve_local(
        self: &Arc<Self>,
        command: SubmitCommand,
        state: SendState,
        action: SendResolution,
    ) -> Result<String, CoreError> {
        let old = command.command_id.to_string();

        match (state, action) {
            /* the same id: the server replays its receipt if it had the first */
            (SendState::Unconfirmed, SendResolution::Retry) => {
                self.redeliver(command)?;

                Ok(old)
            }
            (SendState::Unconfirmed | SendState::Sending, SendResolution::Cancel) => {
                self.drop_pending(&old);

                Ok(old)
            }
            _ => Err(invalid()),
        }
    }

    /* the saved record is replaced on disk, never removed first */
    fn redeliver(self: &Arc<Self>, command: SubmitCommand) -> Result<(), CoreError> {
        let item = self.stored(command)?;

        self.persist_send(&item)?;
        self.move_pending(
            &item.command.command_id.to_string(),
            Some(SendState::Unconfirmed),
            SendState::Sending,
        );
        self.session.run_outbox_item(item, self.epoch);

        Ok(())
    }

    pub fn drop_pending(&self, command_id: &str) {
        self.session.forget_stored(command_id);
        self.session.deliveries().cancel(command_id);

        let mut state = self.lock();

        state
            .live
            .pending
            .retain(|each| each.command.command_id.to_string() != command_id);

        let last = state.live.blocks.last().map(|block| block.ordinal);

        reproject(&self.id, &mut state, last);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);
    }
}
