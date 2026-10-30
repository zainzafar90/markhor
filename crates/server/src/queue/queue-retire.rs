use markhor_contract::ids::{CommandId, ConversationId};
use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* OpenCode keeps a stranded steer in its session; the next turn gets a new one */
pub fn retire_for_unknown_steer(
    conn: &Connection,
    conversation_id: ConversationId,
    command_id: CommandId,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET retire_session = 1
         WHERE conversation_id = ?1 AND harness = 'opencode'
           AND EXISTS (SELECT 1 FROM command_states u JOIN receipts s ON s.command_id = u.command_id
                       WHERE u.command_id = ?2 AND u.status = 'dispatch_unknown'
                         AND u.run_id IS NULL
                         AND COALESCE(u.steer_run_id, s.expected_run_id) IS NOT NULL)",
        params![conversation_id.to_string(), command_id.to_string()],
    )?;

    Ok(())
}
