use markhor_contract::ids::ConversationId;
use markhor_contract::worktree_base::BaseFetch;
use rusqlite::{Connection, OptionalExtension, params};

use crate::op_error::OpError;

/* none: nothing fetched, nothing to warn about */
pub fn save(
    conn: &Connection,
    id: ConversationId,
    fetch: Option<&BaseFetch>,
) -> Result<(), OpError> {
    let Some(fetch) = fetch else {
        return Ok(());
    };

    conn.execute(
        "UPDATE conversations SET base_fetch = ?2 WHERE conversation_id = ?1",
        params![id.to_string(), serde_json::to_string(fetch)?],
    )?;

    Ok(())
}

pub fn load(conn: &Connection, id: ConversationId) -> Result<Option<BaseFetch>, OpError> {
    let json: Option<Option<String>> = conn
        .query_row(
            "SELECT base_fetch FROM conversations WHERE conversation_id = ?1",
            params![id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    Ok(json
        .flatten()
        .map(|json| serde_json::from_str(&json))
        .transpose()?)
}
