use markhor_contract::block::user_block_id;
use markhor_contract::ids::CommandId;
use rusqlite::{Connection, params};

use crate::op_error::OpError;

const EVIDENCE: &str = "its run was unknown when you cancelled";

/* call before the status leaves dispatch_unknown */
pub fn note_cancelled_unknown(conn: &Connection, command_id: CommandId) -> Result<(), OpError> {
    conn.execute(
        "UPDATE blocks SET recovery_outcome = 'unknown', recovery_evidence = ?2
         WHERE block_id = ?1 AND kind = 'user_text' AND recovery_outcome IS NULL
           AND EXISTS (SELECT 1 FROM command_states
                       WHERE command_id = ?3 AND status = 'dispatch_unknown')",
        params![
            user_block_id(command_id).0,
            EVIDENCE,
            command_id.to_string()
        ],
    )?;

    Ok(())
}
