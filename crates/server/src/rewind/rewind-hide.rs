use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use crate::journal::append::to_i64;
use crate::op_error::OpError;

/* queued messages stay shown and run after the cut */
pub const KEEPS_QUEUED: &str = "NOT (kind = 'user_text' AND EXISTS (SELECT 1 FROM command_states q
          WHERE q.command_id = blocks.command_id AND q.status = 'queued'))";

/* live rewind and rebuild both end here */
pub fn hide_from(
    conn: &Connection,
    chat: ConversationId,
    rewind_id: &str,
    from_ordinal: u64,
) -> Result<usize, OpError> {
    let hidden = conn.execute(
        &format!(
            "UPDATE blocks SET rewind_id = ?3
    WHERE conversation_id = ?1 AND ordinal >= ?2 AND rewind_id IS NULL
      AND {KEEPS_QUEUED}"
        ),
        params![chat.to_string(), to_i64(from_ordinal)?, rewind_id],
    )?;

    Ok(hidden)
}

pub fn unhide(conn: &Connection, rewind_id: &str) -> Result<usize, OpError> {
    let shown = conn.execute(
        "UPDATE blocks SET rewind_id = NULL WHERE rewind_id = ?1",
        params![rewind_id],
    )?;

    Ok(shown)
}
