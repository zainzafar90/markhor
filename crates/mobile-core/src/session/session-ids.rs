use markhor_contract::ids::{ApprovalId, ConversationId, QuestionId};
use uuid::Uuid;

use crate::ffi::ffi_error::CoreError;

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
