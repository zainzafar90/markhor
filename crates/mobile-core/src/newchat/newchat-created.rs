use std::sync::{Arc, PoisonError};

use markhor_contract::chat_settings::ChatSettings;
use markhor_contract::ids::ConversationId;
use markhor_contract::worktree_base::BaseFetch;
use markhor_contract::write::ConversationCreatedReply;

use crate::cache::cache_outbox::StoredSend;
use crate::chat::chat_notifier::ChatChange;
use crate::newchat::newchat_memo::ModelOutcome;
use crate::session::session_core::Session;
use crate::wire::wire_api_chat as chat_api;
use crate::wire::wire_result::Failure;

const REFUSED_NOTE: &str = "Your model was not saved; this chat uses the default.";
const UNCONFIRMED_NOTE: &str = "Your model choice could not be confirmed.";

impl Session {
    pub(crate) fn note_base_fetch(&self, chat: &str, reply: &ConversationCreatedReply) {
        if let Some(BaseFetch::FellBack { reason }) = &reply.base_fetch {
            self.new_chat
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .note_base(chat, reason.clone());
        }
    }

    /* once: why the branch may be old */
    pub fn take_base_note(&self, chat: &str) -> Option<String> {
        self.new_chat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take_base_note(chat)
    }

    /* once: the chosen model was not kept */
    pub fn take_model_note(&self, chat: &str) -> Option<String> {
        let outcome = self
            .new_chat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take_model_note(chat)?;

        Some(
            match outcome {
                ModelOutcome::Refused => REFUSED_NOTE,
                ModelOutcome::Unconfirmed => UNCONFIRMED_NOTE,
            }
            .to_owned(),
        )
    }

    fn model_unsaved(&self, chat: &str, failure: &Failure) {
        let outcome = match failure {
            Failure::Rejected { .. } => ModelOutcome::Refused,
            Failure::Unauthorized | Failure::Unknown { .. } => ModelOutcome::Unconfirmed,
        };

        self.new_chat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .note_model(chat, outcome);
        self.live_chats()
            .iter()
            .filter(|ctx| ctx.id == chat)
            .for_each(|ctx| ctx.changed(&[ChatChange::Settings]));
    }

    /* off the send path; command names the model */
    pub(crate) fn pin_model(
        self: &Arc<Self>,
        record: &StoredSend,
        pairing_gen: u64,
        chat: ConversationId,
    ) {
        let Some(model) = record.command.settings.model.clone() else {
            return;
        };
        let body = ChatSettings {
            subagents: None,
            default_model: Some(model),
            permission_mode: None,
            plan: None,
            effort: None,
            expected_settings_revision: None,
        };
        let Some(pinned) = self.pinned_for(record, pairing_gen) else {
            return;
        };

        let session = Arc::clone(self);
        let shown = record.conversation_id.clone();

        self.handle.spawn(async move {
            if let Err(failure) = chat_api::change_settings(&pinned, chat, &body).await {
                tracing::warn!(class = failure.class(), "could not keep the chosen model");
                session.model_unsaved(&shown, &failure);
            }
        });
    }

    pub(crate) fn show_created(&self, record: &StoredSend) {
        self.live_chats()
            .iter()
            .filter(|ctx| ctx.id == record.conversation_id)
            .for_each(|ctx| ctx.show_saved(record));
    }

    pub(crate) fn confirmed_create(self: &Arc<Self>, record: &StoredSend) -> bool {
        match self.outbox.confirm_create(record) {
            Ok(confirmed) => {
                if confirmed {
                    let mut sent = record.clone();

                    sent.create = None;
                    self.show_created(&sent);
                    self.reload_chat(&sent.conversation_id);
                    self.request_refresh(0);
                }

                true
            }
            Err(error) => {
                tracing::warn!(class = error.class(), "could not update the outbox");

                false
            }
        }
    }
}
