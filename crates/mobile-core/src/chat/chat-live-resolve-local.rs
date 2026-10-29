use std::sync::Arc;

use zenro_contract::block::BlockKind;
use zenro_contract::command::{CommandStatus, SubmitCommand};
use zenro_contract::event::ResolveAction;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live::reproject;
use crate::chat::chat_live_resolve::{fresh, invalid, parse};
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;

impl ChatCtx {
    pub async fn resolve_real(
        self: &Arc<Self>,
        command_id: &str,
        action: SendResolution,
    ) -> Result<String, CoreError> {
        self.fence()?;

        let local = self
            .lock()
            .live
            .pending
            .iter()
            .find(|each| each.command.command_id.to_string() == command_id)
            .map(|each| (each.command.clone(), each.state));

        if let Some((command, state)) = local {
            return self.resolve_local(command, state, action);
        }

        let id = parse(command_id)?;
        let status = self.block_status(command_id).ok_or(CoreError::NotPending)?;
        let verb = match (status, action) {
            (CommandStatus::Queued | CommandStatus::Steering, SendResolution::Cancel) => {
                ResolveAction::Cancel
            }
            (CommandStatus::DispatchUnknown, SendResolution::MarkDone) => ResolveAction::MarkDone,
            (CommandStatus::DispatchUnknown, SendResolution::Cancel) => ResolveAction::Cancel,
            (CommandStatus::Failed, SendResolution::Retry) => return self.send_again(command_id),
            _ => return Err(invalid()),
        };

        self.call_resolve(id, verb).await?;

        Ok(command_id.to_owned())
    }

    pub fn block_status(&self, command_id: &str) -> Option<CommandStatus> {
        let state = self.lock();

        match &state.live.blocks.get(&format!("cmd:{command_id}"))?.kind {
            BlockKind::UserText { status, .. } => Some(*status),
            _ => None,
        }
    }

    /* a failed run's message goes again as a new command (a replay would not run) */
    pub fn send_again(self: &Arc<Self>, command_id: &str) -> Result<String, CoreError> {
        let (text, files) = {
            let state = self.lock();
            let block = state
                .live
                .blocks
                .get(&format!("cmd:{command_id}"))
                .ok_or(CoreError::NotPending)?;
            let BlockKind::UserText {
                text, attachments, ..
            } = &block.kind
            else {
                return Err(invalid());
            };

            (
                text.clone(),
                attachments
                    .iter()
                    .map(|each| each.attachment_id)
                    .collect::<Vec<_>>(),
            )
        };
        let command = fresh(text, files, self.session.lock().environment_id);
        let used = command.command_id.to_string();

        self.queue_pending(command)?;

        Ok(used)
    }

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
                self.drop_pending(&old);
                self.queue_pending(command)?;

                Ok(old)
            }
            (SendState::Failed, SendResolution::Retry) => {
                self.drop_pending(&old);

                let again = fresh(
                    command.text,
                    command.attachments,
                    command.expected_environment_id,
                );
                let used = again.command_id.to_string();

                self.queue_pending(again)?;

                Ok(used)
            }
            (SendState::Unconfirmed | SendState::Failed, SendResolution::Cancel) => {
                self.drop_pending(&old);

                Ok(old)
            }
            _ => Err(invalid()),
        }
    }

    pub fn drop_pending(&self, command_id: &str) {
        if let Err(error) = self.session.outbox.remove(command_id) {
            tracing::warn!(class = error.class(), "could not update the outbox");
        }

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
