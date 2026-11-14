use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* a model call's time and the context it read; never commits */
pub fn note_model_activity(
    conn: &Connection,
    conversation_id: ConversationId,
    at: &str,
    context_tokens: Option<u64>,
) -> Result<(), OpError> {
    let tokens = context_tokens
        .map(|tokens| {
            i64::try_from(tokens)
                .map_err(|_| OpError::Persistence(format!("context size {tokens} is too large")))
        })
        .transpose()?;

    conn.execute(
        "UPDATE conversations SET last_model_at = ?2, context_tokens = ?3
         WHERE conversation_id = ?1",
        params![conversation_id.to_string(), at, tokens],
    )?;

    Ok(())
}

#[cfg(test)]
#[path = "conversation-model-activity-tests.rs"]
mod tests;
