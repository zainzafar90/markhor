/* ported from T3 Code (MIT): apps/server/src/storageCleanup.ts */
use markhor_contract::ids::ConversationId;
use rusqlite::Connection;

use crate::op_error::OpError;

/* resume task waits for the limit reset */
pub fn held_for_recovery(conn: &Connection, chat: ConversationId) -> Result<bool, OpError> {
    let held = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM schedule_tasks
         WHERE target_conversation_id = ?1 AND moved_on_seq IS NOT NULL AND enabled = 1)",
        [chat.to_string()],
        |row| row.get(0),
    )?;

    Ok(held)
}
