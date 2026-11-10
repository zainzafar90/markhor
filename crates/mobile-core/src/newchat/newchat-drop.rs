use std::sync::{Arc, PoisonError};

use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;

use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;
use crate::wire::wire_api_writes as writes;

/* dropped unless the send used it */
pub(crate) fn chat_to_drop(
    staged: ConversationId,
    used: Option<ConversationId>,
) -> Option<ConversationId> {
    (used != Some(staged)).then_some(staged)
}

impl Session {
    fn owned_by_saved_send(&self, chat: ConversationId) -> bool {
        let id = chat.to_string();

        self.uncreated()
            .iter()
            .any(|each| each.conversation_id == id)
    }

    /* no empty chat left behind */
    pub async fn drop_staged_chat(
        self: &Arc<Self>,
        staged: &str,
        used: Option<&str>,
        ticket: Option<&str>,
    ) -> Result<(), CoreError> {
        let staged = conversation_id(staged)?;
        let used = used.map(conversation_id).transpose()?;

        let claimed = {
            let mut memo = self.new_chat.lock().unwrap_or_else(PoisonError::into_inner);

            memo.clear_staged(staged);
            memo.is_claimed(staged)
        };

        let Some(chat) = chat_to_drop(staged, used) else {
            return Ok(());
        };

        /* a send in flight or saved owns the chat */
        if claimed || self.owned_by_saved_send(chat) {
            return Ok(());
        }
        let transport = self.pinned_with_ticket(ticket)?;

        match writes::archive_chat(&transport, chat).await {
            Err(failure) if failure.code() == Some(ErrorCode::NotFound) => Ok(()),
            other => self.guard(&transport, other).map(|_| ()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_unused_staged_chat_is_dropped() {
        let (staged, other) = (ConversationId::new_v7(), ConversationId::new_v7());

        assert_eq!(chat_to_drop(staged, None), Some(staged));
        assert_eq!(chat_to_drop(staged, Some(other)), Some(staged));
        assert_eq!(chat_to_drop(staged, Some(staged)), None);
    }
}
