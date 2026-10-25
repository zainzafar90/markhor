use std::path::Path;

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

/* same folder, a parent or a child; whole path parts only */
pub fn run_active_sharing_folder(conn: &Connection, folder: &Path) -> Result<bool, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT DISTINCT c.cwd FROM command_states s
         JOIN conversations c ON c.conversation_id = s.conversation_id
         WHERE s.status IN ('dispatching', 'running')",
    )?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;

    for cwd in rows {
        if shares_folder(folder, Path::new(&cwd?)) {
            return Ok(true);
        }
    }

    Ok(false)
}

/* by whole path parts, so /a/app never matches /a/app-two */
pub fn shares_folder(left: &Path, right: &Path) -> bool {
    left.starts_with(right) || right.starts_with(left)
}

#[cfg(test)]
#[path = "folder-run-active-tests.rs"]
mod tests;
