use std::sync::Arc;

use zenro_contract::block::BlockKind;
use zenro_contract::command::{CommandStatus, SubmitCommand};
use zenro_contract::event::ResolveAction;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_derived_id::{RETRY_FAILED, SEND_AGAIN, derived_id};
use crate::chat::chat_live_resolve::{fresh, invalid, parse};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_composer::SendResolution;

impl ChatCtx {
    /* returns the id of the message the action left behind */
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
            .map(|each| each.state);

        if let Some(state) = local {
            self.resolve_local(command_id, state, action).await?;

            return Ok(command_id.to_owned());
        }

        let id = parse(command_id)?;
        let status = self.block_status(command_id).ok_or(CoreError::NotPending)?;

        match (status, action) {
            (
                CommandStatus::Queued | CommandStatus::Steering | CommandStatus::DispatchUnknown,
                SendResolution::Cancel,
            ) => self.call_resolve(id, ResolveAction::Cancel).await?,
            (CommandStatus::DispatchUnknown, SendResolution::MarkDone) => {
                self.call_resolve(id, ResolveAction::MarkDone).await?;
            }
            (CommandStatus::DispatchUnknown, SendResolution::SendAsNew) => {
                self.call_resolve(id, ResolveAction::Cancel).await?;

                return self.send_derived(command_id, SEND_AGAIN);
            }
            (CommandStatus::Failed, SendResolution::Retry) => {
                return self.send_derived(command_id, RETRY_FAILED);
            }
            _ => return Err(invalid()),
        }

        Ok(command_id.to_owned())
    }

    pub fn block_status(&self, command_id: &str) -> Option<CommandStatus> {
        let state = self.lock();

        match &state.live.blocks.get(&format!("cmd:{command_id}"))?.kind {
            BlockKind::UserText { status, .. } => Some(*status),
            _ => None,
        }
    }

    /* the server row's message under an id every repeat derives again */
    fn send_derived(self: &Arc<Self>, command_id: &str, domain: &str) -> Result<String, CoreError> {
        let original = parse(command_id)?;
        let command = SubmitCommand {
            command_id: derived_id(domain, original),
            ..self.block_command(command_id)?
        };
        let used = command.command_id.to_string();

        self.queue_once(command)?;

        Ok(used)
    }

    fn block_command(&self, command_id: &str) -> Result<SubmitCommand, CoreError> {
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

        Ok(fresh(
            text.clone(),
            files,
            self.session.lock().environment_id,
        ))
    }
}
