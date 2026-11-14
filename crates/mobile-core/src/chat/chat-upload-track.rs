use std::sync::Arc;

use markhor_contract::command::SubmitCommand;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_demo_misc::refresh_demo_rows;
use crate::chat::chat_live_resolve_local::reproject_pending;
use crate::chat::chat_live_send::files_in;
use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_state::{ChatState, Pending};
use crate::chat::chat_upload_phase::{UploadPhase, advanced};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;

/* an id nobody tracks came from the server */
pub fn phase_in(state: &ChatState, id: &str) -> UploadPhase {
    state
        .live
        .uploads
        .get(id)
        .cloned()
        .unwrap_or(UploadPhase::Ready)
}

fn waiting_on(state: &ChatState, command: &SubmitCommand) -> bool {
    command
        .attachments
        .iter()
        .any(|id| !phase_in(state, &id.to_string()).settled())
}

impl ChatCtx {
    pub fn set_phase(self: &Arc<Self>, id: &str, phase: UploadPhase) {
        let ready = phase.settled();
        let mut state = self.lock();

        state.live.uploads.insert(id.to_owned(), phase);

        if self.session.demo {
            refresh_demo_rows(&mut state);
        } else if !state.live.pending.is_empty() {
            reproject_pending(&self.id, &mut state);
        }

        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);

        if ready {
            self.release_ready();
        }
    }

    pub fn report(
        self: &Arc<Self>,
        id: markhor_contract::ids::AttachmentId,
        sent: u64,
        total: u64,
    ) {
        let key = id.to_string();
        let now = self
            .lock()
            .live
            .uploads
            .get(&key)
            .cloned()
            .unwrap_or(UploadPhase::Ready);

        self.set_phase(&key, advanced(&now, sent, total));
    }

    /* an error before the upload began still fails the tile */
    pub fn note_failed(
        self: &Arc<Self>,
        id: Option<markhor_contract::ids::AttachmentId>,
        result: Result<String, CoreError>,
    ) -> Result<String, CoreError> {
        if let (Err(error), Some(id)) = (&result, id) {
            let key = id.to_string();

            if !matches!(
                self.lock().live.uploads.get(&key),
                Some(UploadPhase::Failed { .. })
            ) {
                self.set_phase(
                    &key,
                    UploadPhase::Failed {
                        reason: error.class().to_owned(),
                    },
                );
            }
        }

        result
    }

    /* a send with images still going up shows at once */
    pub fn hold_for_uploads(&self, command: &SubmitCommand) -> bool {
        let mut state = self.lock();

        if !waiting_on(&state, command) {
            return false;
        }

        let files = files_in(&state, command);

        state.live.awaiting.push(command.clone());
        state.live.pending.push(Pending {
            command: command.clone(),
            state: SendState::Queued,
            files,
            reason: None,
        });
        reproject_pending(&self.id, &mut state);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);

        true
    }

    /* the last image landing lets the send go */
    pub fn release_ready(self: &Arc<Self>) {
        let ready: Vec<SubmitCommand> = {
            let mut state = self.lock();
            let held = std::mem::take(&mut state.live.awaiting);
            let (go, keep): (Vec<_>, Vec<_>) = held
                .into_iter()
                .partition(|command| !waiting_on(&state, command));

            state.live.awaiting = keep;
            go
        };

        for command in ready {
            self.send_held(command);
        }
    }

    fn send_held(self: &Arc<Self>, command: SubmitCommand) {
        let id = command.command_id;

        self.set_pending_state(id, SendState::Sending, None);

        if let Err(error) = self.queue_pending(command) {
            tracing::warn!(class = error.class(), "a held send could not be saved");
            self.set_pending_state(id, SendState::Rejected, Some(error.class().to_owned()));
        }
    }

    fn set_pending_state(
        &self,
        id: markhor_contract::ids::CommandId,
        next: SendState,
        reason: Option<String>,
    ) {
        let mut state = self.lock();

        if let Some(each) = state
            .live
            .pending
            .iter_mut()
            .find(|each| each.command.command_id == id)
        {
            each.state = next;
            each.reason = reason;
        }

        reproject_pending(&self.id, &mut state);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);
    }

    /* the person gave up on a send still waiting */
    pub fn cancel_waiting(&self, command_id: &str) -> bool {
        let mut state = self.lock();
        let before = state.live.awaiting.len();

        state
            .live
            .awaiting
            .retain(|command| command.command_id.to_string() != command_id);

        if state.live.awaiting.len() == before {
            return false;
        }

        state
            .live
            .pending
            .retain(|each| each.command.command_id.to_string() != command_id);
        reproject_pending(&self.id, &mut state);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);

        true
    }
}

#[cfg(test)]
#[path = "chat-upload-track-tests.rs"]
mod tests;
