use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::ids::ConversationId;
use zenro_contract::session_cut::StoredCut;

use crate::op_error::OpError;

/* the cut waits on the chat until a turn starts from it */
pub fn read_cut(conn: &Connection, chat: ConversationId) -> Result<Option<StoredCut>, OpError> {
    let json: Option<Option<String>> = conn
        .query_row(
            "SELECT cut FROM conversations WHERE conversation_id = ?1",
            params![chat.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    match json.flatten() {
        Some(json) => Ok(Some(serde_json::from_str(&json)?)),
        None => Ok(None),
    }
}

pub fn write_cut(
    conn: &Connection,
    chat: ConversationId,
    cut: Option<&StoredCut>,
) -> Result<(), OpError> {
    let json = cut.map(serde_json::to_string).transpose()?;

    conn.execute(
        "UPDATE conversations SET cut = ?2 WHERE conversation_id = ?1",
        params![chat.to_string(), json],
    )?;

    Ok(())
}

/* a turn started from the cut; undo is over */
pub fn settle_on_start(conn: &Connection, chat: ConversationId) -> Result<(), OpError> {
    write_cut(conn, chat, None)?;
    conn.execute(
        "UPDATE conversations SET retire_session = 0 WHERE conversation_id = ?1",
        params![chat.to_string()],
    )?;
    conn.execute(
        "UPDATE rewinds SET state = 'sealed' WHERE conversation_id = ?1 AND state = 'active'",
        params![chat.to_string()],
    )?;

    Ok(())
}
