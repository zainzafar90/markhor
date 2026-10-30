use markhor_contract::write::{ConversationMode, CreateConversation};
use rusqlite::{Connection, OptionalExtension, params};

use crate::op_error::OpError;
use crate::worktree::branch_name::require_ref;

pub fn require_new_worktree(body: &CreateConversation) -> Result<(), OpError> {
    let Some(branch) = &body.branch else {
        return Ok(());
    };

    if body.mode != Some(ConversationMode::Worktree) || body.reuse_worktree.is_some() {
        return Err(OpError::invalid("branch needs a new worktree"));
    }

    require_ref(branch)
}

pub fn matches_original(conn: &Connection, body: &CreateConversation) -> Result<bool, OpError> {
    let Some(branch) = &body.branch else {
        return Ok(true);
    };
    let original: Option<String> = conn
        .query_row(
            "SELECT json_extract(envelope, '$.data.branch') FROM journal
             WHERE conversation_id = ?1 AND type = 'worktree.created' ORDER BY seq LIMIT 1",
            params![body.conversation_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    Ok(original.as_ref() == Some(branch))
}
