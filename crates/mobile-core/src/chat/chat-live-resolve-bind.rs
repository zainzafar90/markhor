use std::sync::Arc;

use zenro_contract::command::SubmitCommand;
use zenro_contract::event::ResolveAction;
use zenro_contract::ids::{CommandId, EnvironmentId};

use crate::cache::cache_outbox::{Bound, Disposition, StoredSend};
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live::reproject;
use crate::chat::chat_live_resolve::fresh;
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;
use crate::wire::wire_api_chat as api;

/* the original's text under its own id, as a durable record */
pub fn shadow(
    id: CommandId,
    text: String,
    files: Vec<zenro_contract::ids::AttachmentId>,
    environment: Option<EnvironmentId>,
) -> SubmitCommand {
    SubmitCommand {
        command_id: id,
        ..fresh(text, files, environment)
    }
}

impl ChatCtx {
    /* one durable replacement per original; repeats and relaunches reuse it */
    pub fn bind_replacement(
        self: &Arc<Self>,
        original: SubmitCommand,
        hold: Disposition,
    ) -> Result<String, CoreError> {
        let generation = self.fenced_generation()?;
        let replacement = fresh(
            original.text.clone(),
            original.attachments.clone(),
            original.expected_environment_id,
        );
        let item = self.stored(replacement)?;
        let mut record = self.stored(original)?;

        record.disposition = hold;

        match self
            .session
            .outbox
            .replace(record, item.clone(), generation)?
        {
            Bound::New => {
                let used = item.command.command_id.to_string();

                self.start_pending(item);

                Ok(used)
            }
            Bound::Again(used) => {
                self.session.restore_outbox();

                Ok(used.to_string())
            }
        }
    }

    pub fn note_uncertain(&self, command_id: &str) {
        let mut state = self.lock();
        let from = state
            .live
            .blocks
            .get(&format!("cmd:{command_id}"))
            .map(|block| block.ordinal);

        state.live.uncertain.insert(command_id.to_owned());
        reproject(&self.id, &mut state, from);
        drop(state);
        self.changed(&[ChatChange::Rows, ChatChange::Composer]);
    }
}

impl Session {
    /* the server cancel is owed until it lands; the record says so until then */
    pub async fn cancel_unknown(self: &Arc<Self>, mut record: StoredSend) -> Result<(), CoreError> {
        let generation = self.outbox.generation();
        let id = record.command.command_id;
        let transport = self.transport()?;
        let result = api::resolve_command(&transport, id, ResolveAction::Cancel).await;

        self.guard(&transport, result)?;

        let chat = record.conversation_id.clone();

        record.disposition = Disposition::CancelledUnknown;
        self.outbox.settle(record, generation)?;
        self.live_chats()
            .iter()
            .filter(|ctx| ctx.id == chat)
            .for_each(|ctx| ctx.note_uncertain(&id.to_string()));

        Ok(())
    }

    /* cancels that never reached the server go again on reconnect */
    pub fn retry_resolutions(self: &Arc<Self>) {
        let Some(origin) = self
            .lock()
            .pairing
            .as_ref()
            .map(|pairing| pairing.origin.clone())
        else {
            return;
        };
        let owed = match self.outbox.records(&origin) {
            Ok(records) => records,
            Err(error) => {
                tracing::warn!(class = error.class(), "could not read the outbox");

                return;
            }
        };

        owed.into_iter()
            .filter(|record| record.disposition == Disposition::ResolvePending)
            .for_each(|record| {
                let session = Arc::clone(self);

                self.handle.spawn(async move {
                    if let Err(error) = session.cancel_unknown(record).await {
                        tracing::debug!(class = error.class(), "could not close an old message");
                    }
                });
            });
    }
}
