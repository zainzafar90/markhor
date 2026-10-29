use std::sync::Arc;

use zenro_contract::block::BlockKind;
use zenro_contract::command::CommandStatus;
use zenro_contract::event::ResolveAction;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live_resolve::{fresh, invalid, parse};
use crate::ffi::ffi_error::CoreError;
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
            (CommandStatus::DispatchUnknown, SendResolution::SendAsNew) => {
                return self.send_unknown_again(command_id).await;
            }
            (CommandStatus::Failed, SendResolution::Retry | SendResolution::SendAsNew) => {
                return self.send_again(command_id);
            }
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

    /* the old row is cancelled only after the new send is saved */
    async fn send_unknown_again(self: &Arc<Self>, command_id: &str) -> Result<String, CoreError> {
        let used = self.send_again(command_id)?;

        if let Err(error) = self
            .call_resolve(parse(command_id)?, ResolveAction::Cancel)
            .await
        {
            tracing::debug!(class = error.class(), "could not close the old message");
        }

        Ok(used)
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
}
