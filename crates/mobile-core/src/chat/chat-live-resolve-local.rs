use std::sync::Arc;

use crate::cache::cache_outbox::StoredSend;
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live::reproject;
use crate::chat::chat_live_apply::state_low;
use crate::chat::chat_live_resolve::invalid;
use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_state::Pending;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::SendResolution;

impl ChatCtx {
    /* a send the server has not acknowledged: stop it, send it again, or let it go */
    pub async fn resolve_local(
        self: &Arc<Self>,
        id: &str,
        state: SendState,
        action: SendResolution,
    ) -> Result<(), CoreError> {
        match (state, action) {
            (SendState::Sending, SendResolution::Stop) => self.stop_delivery(id),
            (SendState::Unconfirmed, SendResolution::Retry) => self.retry_delivery(id),
            /* a second tap while the first is already sending */
            (SendState::Sending, SendResolution::Retry) => Ok(()),
            (SendState::Unconfirmed, SendResolution::Discard) => self.discard_held(id).await,
            _ => Err(invalid()),
        }
    }

    fn stop_delivery(&self, id: &str) -> Result<(), CoreError> {
        if !self.session.outbox.hold(id, None)? {
            return Err(CoreError::NotPending);
        }

        self.move_pending(id, Some(SendState::Sending), SendState::Unconfirmed);
        self.session.notify_unsent();

        Ok(())
    }

    fn retry_delivery(self: &Arc<Self>, id: &str) -> Result<(), CoreError> {
        let pairing_id = self
            .session
            .lock()
            .pairing
            .as_ref()
            .map(|each| each.pairing_id.clone())
            .ok_or(CoreError::Unpaired)?;

        if !self.session.outbox.retry(id, &pairing_id)? {
            return Err(CoreError::NotPending);
        }

        self.move_pending(id, Some(SendState::Unconfirmed), SendState::Sending);
        self.session.notify_unsent();
        self.session.wake_delivery();

        Ok(())
    }

    pub fn drop_pending(&self, command_id: &str) {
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

    /* a row for a saved send, once */
    pub fn show_saved(&self, item: &StoredSend) {
        let mut state = self.lock();

        if state
            .live
            .pending
            .iter()
            .any(|each| each.command.command_id == item.command.command_id)
        {
            return;
        }

        state.live.pending.push(Pending {
            command: item.command.clone(),
            state: SendState::Sending,
            files: item.files.clone(),
        });
        reproject_pending(&self.id, &mut state);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);
    }

    pub fn pending_state(&self, command_id: &str, next: SendState) {
        self.move_pending(command_id, None, next);
    }

    /* from: only a send still in that state moves */
    pub fn move_pending(&self, command_id: &str, from: Option<SendState>, next: SendState) {
        let mut state = self.lock();
        let Some(pending) = state
            .live
            .pending
            .iter_mut()
            .find(|each| each.command.command_id.to_string() == command_id)
            .filter(|each| from.is_none_or(|from| each.state == from))
        else {
            return;
        };

        pending.state = next;
        let low = state_low(&state);

        reproject(&self.id, &mut state, low);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);
    }
}

fn reproject_pending(chat: &str, state: &mut crate::chat::chat_state::ChatState) {
    let last = state.live.blocks.last().map(|block| block.ordinal);

    reproject(chat, state, last);
}
