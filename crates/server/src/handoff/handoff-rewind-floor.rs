use markhor_contract::ids::{ConversationId, RunId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::journal::append::to_u64;
use crate::op_error::OpError;

/* run's first live divider, capped at from_ordinal */
pub fn divider_floor(
    conn: &Connection,
    chat: ConversationId,
    run: RunId,
    from_ordinal: u64,
) -> Result<u64, OpError> {
    let found: Option<i64> = conn
        .query_row(
            "SELECT MIN(ordinal) FROM blocks WHERE conversation_id = ?1 AND run_id = ?2
             AND kind = 'agent_switch' AND rewind_id IS NULL",
            params![chat.to_string(), run.to_string()],
            |row| row.get(0),
        )
        .optional()?
        .flatten();

    match found {
        Some(ordinal) => Ok(to_u64(ordinal)?.min(from_ordinal)),
        None => Ok(from_ordinal),
    }
}
