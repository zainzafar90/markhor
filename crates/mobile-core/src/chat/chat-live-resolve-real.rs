use std::sync::Arc;

use zenro_contract::block::BlockKind;
use zenro_contract::command::{CommandStatus, SubmitCommand};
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
            (
                CommandStatus::DispatchUnknown | CommandStatus::Failed,
                SendResolution::Retry | SendResolution::SendAsNew,
            ) => {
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

    /* a failed run's message goes again as a new command (a replay would not run) */
    pub fn send_again(self: &Arc<Self>, command_id: &str) -> Result<String, CoreError> {
        let original = self.block_command(command_id)?;
        let command = fresh(
            original.text,
            original.attachments,
            original.expected_environment_id,
        );
        let used = command.command_id.to_string();

        self.queue_pending(command)?;

        Ok(used)
    }

    /* the server row's message, under its own id */
    fn block_command(&self, command_id: &str) -> Result<SubmitCommand, CoreError> {
        let id = parse(command_id)?;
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
        let files = attachments.iter().map(|each| each.attachment_id).collect();

        Ok(SubmitCommand {
            command_id: id,
            ..fresh(text.clone(), files, self.session.lock().environment_id)
        })
    }
}
