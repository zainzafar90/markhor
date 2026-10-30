use std::sync::Arc;

use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::ResolveAction;
use markhor_contract::ids::CommandId;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live_resolve::{invalid, parse};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;
use crate::wire::wire_api_writes as writes;

impl ChatCtx {
    /* returns the id of the message the action left behind */
    pub async fn resolve_real(
        self: &Arc<Self>,
        command_id: &str,
        action: SendResolution,
    ) -> Result<String, CoreError> {
        self.fence()?;

        if let Some(state) = self.unacknowledged(command_id) {
            self.resolve_local(command_id, state, action).await?;

            return Ok(command_id.to_owned());
        }

        let id = parse(command_id)?;
        let status = self.known_status(command_id).ok_or(CoreError::NotPending)?;

        match (status, action) {
            (
                CommandStatus::Queued | CommandStatus::Steering | CommandStatus::DispatchUnknown,
                SendResolution::Cancel,
            ) => self.call_resolve(id, ResolveAction::Cancel).await?,
            (CommandStatus::DispatchUnknown, SendResolution::MarkDone) => {
                self.call_resolve(id, ResolveAction::MarkDone).await?;
            }
            (CommandStatus::DispatchUnknown, SendResolution::SendAsNew)
                if self.lock().live.bound.contains(command_id) =>
            {
                return Err(CoreError::invalid(
                    "An earlier version already sent this again. Mark it done or cancel it.",
                ));
            }
            (CommandStatus::DispatchUnknown, SendResolution::SendAsNew)
            | (CommandStatus::Failed | CommandStatus::Interrupted, SendResolution::Retry) => {
                return self.send_again(id).await;
            }
            _ => return Err(invalid()),
        }

        Ok(command_id.to_owned())
    }

    /* the server makes the new command; its row comes back from the server */
    async fn send_again(self: &Arc<Self>, original: CommandId) -> Result<String, CoreError> {
        let transport = self.pinned()?;
        let result = writes::send_again(&transport, original).await;
        let reply = self.settle(&transport, result)?;

        self.reload();

        Ok(reply.command_id.to_string())
    }

    /* a send the server has not answered yet: only the outbox knows it */
    fn unacknowledged(&self, command_id: &str) -> Option<SendState> {
        self.pending_state_of(command_id).filter(|state| {
            matches!(
                state,
                SendState::Sending | SendState::Unconfirmed | SendState::Checking
            )
        })
    }

    fn pending_state_of(&self, command_id: &str) -> Option<SendState> {
        self.lock()
            .live
            .pending
            .iter()
            .find(|each| each.command.command_id.to_string() == command_id)
            .map(|each| each.state)
    }

    /* the server's row, or the receipt's status while that row has not arrived */
    pub fn known_status(&self, command_id: &str) -> Option<CommandStatus> {
        let from_row = {
            let state = self.lock();

            state
                .live
                .blocks
                .get(&format!("cmd:{command_id}"))
                .and_then(|block| match &block.kind {
                    BlockKind::UserText { status, .. } => Some(*status),
                    _ => None,
                })
        };

        from_row.or_else(|| match self.pending_state_of(command_id)? {
            SendState::DispatchUnknown => Some(CommandStatus::DispatchUnknown),
            SendState::Failed => Some(CommandStatus::Failed),
            SendState::Queued => Some(CommandStatus::Queued),
            SendState::Steering => Some(CommandStatus::Steering),
            _ => None,
        })
    }
}
