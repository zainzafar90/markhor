use std::sync::Arc;

use zenro_contract::command::SubmitCommand;

use crate::cache::cache_outbox::Disposition;
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live::reproject;
use crate::chat::chat_live_resolve::{fresh, invalid};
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
            (SendState::Failed, SendResolution::Retry | SendResolution::SendAsNew) => {
                let again = fresh(
                    command.text,
                    command.attachments,
                    command.expected_environment_id,
                );
                let used = again.command_id.to_string();

                self.queue_pending(again)?;
                self.drop_pending(&old);

                Ok(used)
            }
            (SendState::DispatchUnknown, SendResolution::SendAsNew) => {
                let used = self.bind_replacement(command, Disposition::CancelledUnknown)?;

                self.move_pending(&old, None, SendState::CancelledUnknown);

                Ok(used)
            }
            (SendState::Unconfirmed | SendState::Sending, SendResolution::Cancel) => {
                self.disown(&old)?;

                Ok(old)
            }
            (SendState::DispatchUnknown, SendResolution::Cancel) => {
                self.keep(
                    &old,
                    Disposition::CancelledUnknown,
                    SendState::CancelledUnknown,
                )?;

                Ok(old)
            }
            (SendState::DispatchUnknown, SendResolution::MarkDone) => {
                self.keep(&old, Disposition::Done, SendState::Sent)?;

                Ok(old)
            }
            (SendState::Failed, SendResolution::Cancel | SendResolution::MarkDone) => {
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

    /* cancel stops our delivery but cannot undo a request already out */
    fn disown(&self, command_id: &str) -> Result<(), CoreError> {
        self.keep(
            command_id,
            Disposition::MayHaveRun,
            SendState::DispatchUnknown,
        )?;
        self.session.deliveries().cancel(command_id);

        Ok(())
    }

    /* the decision stays on disk and on screen; nothing is deleted */
    fn keep(&self, command_id: &str, how: Disposition, shown: SendState) -> Result<(), CoreError> {
        let generation = self.fenced_generation()?;

        if !self
            .session
            .outbox
            .set_disposition(command_id, how, generation)?
        {
            return Err(CoreError::NotPending);
        }

        self.move_pending(command_id, None, shown);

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
