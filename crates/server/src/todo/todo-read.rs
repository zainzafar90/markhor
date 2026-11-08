use markhor_contract::ids::{ConversationId, EnvironmentId};
use markhor_contract::todo_list::{TodoItem, TodoListReply};
use rusqlite::{Connection, OptionalExtension, params};

use crate::journal::append::to_u64;
use crate::op_error::OpError;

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

pub fn read_explanation(conn: &Connection, seq: u64) -> Result<Option<String>, OpError> {
    let found: Option<Option<String>> = conn
        .query_row(
            "SELECT json_extract(envelope, '$.data.explanation') FROM journal WHERE seq = ?1",
            params![
                i64::try_from(seq).map_err(|_| OpError::Persistence("seq overflow".to_owned()))?
            ],
            |row| row.get(0),
        )
        .optional()?;

    Ok(found.flatten())
}

/* the list and its note in one read */
pub fn read_todo_reply(
    conn: &Connection,
    environment_id: EnvironmentId,
    conversation_id: ConversationId,
) -> Result<TodoListReply, OpError> {
    let (seq, items) = read_todos(conn, conversation_id)?;

    Ok(TodoListReply {
        environment_id,
        conversation_id,
        seq,
        items,
        explanation: read_explanation(conn, seq)?,
    })
}
