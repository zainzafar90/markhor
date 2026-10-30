use markhor_contract::ids::ConversationId;
use markhor_contract::todo_list::TodoItem;
use rusqlite::{Connection, OptionalExtension, params};

use crate::journal::append::to_u64;
use crate::op_error::OpError;

/* the current list and the seq it came from */
pub fn read_todos(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<(u64, Vec<TodoItem>), OpError> {
    let row = conn
        .query_row(
            "SELECT c.conversation_id IS NOT NULL, t.seq, t.items FROM conversations c
             LEFT JOIN todo_lists t ON t.conversation_id = c.conversation_id
             WHERE c.conversation_id = ?1",
            params![conversation_id.to_string()],
            |row| {
                Ok((
                    row.get::<_, bool>(0)?,
                    row.get::<_, Option<i64>>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            },
        )
        .optional()?;

    let Some((_, seq, items)) = row else {
        return Err(OpError::not_found("conversation not found"));
    };

    match (seq, items) {
        (Some(seq), Some(items)) => Ok((to_u64(seq)?, serde_json::from_str(&items)?)),
        _ => Ok((0, Vec::new())),
    }
}
