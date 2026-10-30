use std::sync::Arc;

use markhor_contract::command::CommandStatus;
use markhor_contract::write::AbandonReply;

use crate::cache::cache_outbox::{Phase, StoredSend};
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live_resolve::parse;
use crate::chat::chat_project_bits::send_state;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::SendState;
use crate::wire::wire_api_writes as writes;

const CHECK_FAILED: &str = "Could not check. Try again.";

impl ChatCtx {
    /* the server fences the id first; the record goes only after its answer */
    pub async fn discard_held(self: &Arc<Self>, id: &str) -> Result<(), CoreError> {
        let attempt = self.session.outbox.begin_discard(id)?;
        let ended = self.discard_begun(id, attempt).await;

        self.session.outbox.end_discard(id);

        ended
    }

    async fn discard_begun(self: &Arc<Self>, id: &str, attempt: u64) -> Result<(), CoreError> {
        let command = parse(id)?;

        /* the server never heard of this chat, so nobody is asked */
        if self.session.outbox.is_uncreated(id) {
            return self.drop_uncreated(id, attempt);
        }

        self.move_pending(id, Some(SendState::Unconfirmed), SendState::Checking);

        let asked = self.ask_abandon(command).await;
        let reply = match asked {
            Ok(reply) => reply,
            Err(error) => {
                self.move_pending(id, Some(SendState::Checking), SendState::Unconfirmed);

                return Err(error);
            }
        };

        match reply {
            AbandonReply::Abandoned => self.drop_held(id, attempt),
            AbandonReply::Exists { status } => self.adopt_server_row(id, status),
        }
    }

    fn drop_uncreated(self: &Arc<Self>, id: &str, attempt: u64) -> Result<(), CoreError> {
        self.drop_held(id, attempt)?;
        self.session
            .new_chat
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .forget();
        self.session.notify_unsent();

        Ok(())
    }

    async fn ask_abandon(
        &self,
        command: markhor_contract::ids::CommandId,
    ) -> Result<AbandonReply, CoreError> {
        let (transport, chat) = (self.pinned()?, self.chat_id()?);
        let result = writes::abandon_command(&transport, chat, command).await;

        self.fence()?;

        self.session
            .guard(&transport, result)
            .map_err(|error| match error {
                CoreError::Unpaired => error,
                _ => CoreError::invalid(CHECK_FAILED),
            })
    }

    /* only a delete that matched leaves the row; anything else is re-read */
    fn drop_held(self: &Arc<Self>, id: &str, attempt: u64) -> Result<(), CoreError> {
        match self.session.outbox.remove_if(id, Phase::Held, attempt) {
            Ok(true) => {
                self.drop_pending(id);

                Ok(())
            }
            Ok(false) => {
                self.show_record(id);

                Err(CoreError::invalid(
                    "It changed while discarding. Try again.",
                ))
            }
            Err(error) => {
                self.move_pending(id, Some(SendState::Checking), SendState::Unconfirmed);

                Err(error)
            }
        }
    }

    /* the server holds it, so its own row replaces the local copy */
    fn adopt_server_row(
        self: &Arc<Self>,
        id: &str,
        status: CommandStatus,
    ) -> Result<(), CoreError> {
        /* the row shows the server's state even if the reload below fails */
        let shown = send_state(status);

        self.move_pending(id, Some(SendState::Checking), shown);

        if let Err(error) = self.session.outbox.remove_seen(&[id.to_owned()]) {
            self.move_pending(id, Some(shown), SendState::Unconfirmed);

            return Err(error);
        }

        self.reload();

        Ok(())
    }

    /* the row follows whatever the record is now */
    fn show_record(self: &Arc<Self>, id: &str) {
        let record: Option<StoredSend> = self
            .origin()
            .and_then(|origin| self.session.outbox.pending(&origin).ok())
            .and_then(|all| all.into_iter().find(|each| each.id() == id));
        let shown = match record.map(|each| each.phase) {
            Some(Phase::Deliver) => SendState::Sending,
            Some(Phase::Held) => SendState::Unconfirmed,
            None => return self.reload(),
        };

        self.move_pending(id, Some(SendState::Checking), shown);
    }
}
