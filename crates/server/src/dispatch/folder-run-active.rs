use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* any chat on this folder has a dispatching or running command */
pub fn run_active_in_folder(conn: &Connection, folder: &str) -> Result<bool, OpError> {
    let active = conn.query_row(
        "SELECT EXISTS (
             SELECT 1 FROM conversations c
             JOIN command_states s ON s.conversation_id = c.conversation_id
             WHERE c.cwd = ?1 AND s.status IN ('dispatching', 'running'))",
        params![folder],
        |row| row.get(0),
    )?;

    Ok(active)
}
