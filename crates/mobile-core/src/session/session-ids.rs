use markhor_contract::ids::{ApprovalId, ConversationId, QuestionId};
use uuid::Uuid;

use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;

fn parse(text: &str, what: &str) -> Result<Uuid, CoreError> {
    Uuid::parse_str(text).map_err(|_| CoreError::Invalid {
        reason: format!("{what} is not a valid id"),
    })
}

pub fn conversation_id(text: &str) -> Result<ConversationId, CoreError> {
    parse(text, "the chat").map(ConversationId)
}

pub fn approval_id(text: &str) -> Result<ApprovalId, CoreError> {
    parse(text, "the approval").map(ApprovalId)
}

pub fn question_id(text: &str) -> Result<QuestionId, CoreError> {
    parse(text, "the question").map(QuestionId)
}

impl Session {
    /* none skips the check: demo has no ticket */
    pub(crate) fn check_ticket(&self, ticket: Option<&str>) -> Result<(), CoreError> {
        let Some(held) = ticket else {
            return Ok(());
        };

        match self.saved_pairing() {
            Some(pairing) if pairing.credential_id == held => Ok(()),
            _ => Err(CoreError::invalid(
                "this server was replaced; the chat belongs to the old one",
            )),
        }
    }
}
