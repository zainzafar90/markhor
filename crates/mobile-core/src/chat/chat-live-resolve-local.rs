use std::sync::Arc;

use crate::cache::cache_outbox::{StoredFile, StoredSend};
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
    pub async fn resolve_local(
        self: &Arc<Self>,
        id: &str,
        state: SendState,
        action: SendResolution,
    ) -> Result<(), CoreError> {
        match (state, action) {
            (SendState::Sending, SendResolution::Stop) => self.stop_delivery(id),
            (SendState::Unconfirmed, SendResolution::Retry) => self.retry_delivery(id),
            /* a second tap while already sending */
            (SendState::Sending, SendResolution::Retry) => Ok(()),
            (SendState::Unconfirmed | SendState::Rejected, SendResolution::Discard) => {
                self.discard_held(id).await
            }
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
        self.fence()?;

        if !self.session.outbox.retry(id)? {
            return Err(CoreError::NotPending);
        }

        self.move_pending(id, Some(SendState::Unconfirmed), SendState::Sending);
        self.session.notify_unsent();
        self.session.wake_delivery();

        Ok(())
    }

    pub fn pending_rejected(&self, command_id: &str, reason: &str) {
        let mut state = self.lock();

        if let Some(pending) = state
            .live
            .pending
            .iter_mut()
            .find(|each| each.command.command_id.to_string() == command_id)
        {
            pending.state = SendState::Rejected;
            pending.reason = Some(reason.to_owned());
        }

        let low = state_low(&state);

        reproject(&self.id, &mut state, low);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);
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
            reason: None,
        });
        reproject_pending(&self.id, &mut state);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);
    }

    /* the old failed row stops offering Retry */
    pub fn mark_retried(&self, command_id: &str) {
        if let Some(pairing_id) = self.pairing_id()
            && let Err(error) = self.session.retried.add(&pairing_id, command_id)
        {
            tracing::warn!(class = error.class(), "a retried send was not saved");
        }

        let mut state = self.lock();

        state.live.retried.insert(command_id.to_owned());

        let at = state
            .live
            .blocks
            .get(&format!("cmd:{command_id}"))
            .map(|block| block.ordinal);

        reproject(&self.id, &mut state, at);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);
    }

    /* a name found after the row showed */
    pub fn pending_files(&self, command_id: &str, files: Vec<StoredFile>) {
        let mut state = self.lock();
        let Some(pending) = state
            .live
            .pending
            .iter_mut()
            .find(|each| each.command.command_id.to_string() == command_id)
        else {
            return;
        };

        pending.files = files;
        reproject_pending(&self.id, &mut state);
        drop(state);
        self.changed(&[ChatChange::Rows]);
    }

    pub fn pending_state(&self, command_id: &str, next: SendState) {
        self.move_pending(command_id, None, next);
    }

    /* only a send still in from moves */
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

pub(crate) fn reproject_pending(chat: &str, state: &mut crate::chat::chat_state::ChatState) {
    let last = state.live.blocks.last().map(|block| block.ordinal);

    reproject(chat, state, last);
}
