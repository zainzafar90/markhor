use std::path::Path;

use rusqlite::Connection;

use crate::op_error::OpError;

/* any chat on this folder has a dispatching or running command */
pub fn run_active_in_folder(conn: &Connection, folder: &str) -> Result<bool, OpError> {
    run_active_sharing_folder(conn, Path::new(folder))
}

/* same folder, a parent or a child; whole path parts only */
pub fn run_active_sharing_folder(conn: &Connection, folder: &Path) -> Result<bool, OpError> {
    active_cwds_match(conn, |cwd| shares_folder(folder, cwd))
}

/* the folder itself or a child; never a parent */
pub fn run_active_within(conn: &Connection, folder: &Path) -> Result<bool, OpError> {
    active_cwds_match(conn, |cwd| cwd.starts_with(folder))
}

/* by whole path parts, so /a/app never matches /a/app-two */
pub fn shares_folder(left: &Path, right: &Path) -> bool {
    left.starts_with(right) || right.starts_with(left)
}

fn active_cwds_match(conn: &Connection, matches: impl Fn(&Path) -> bool) -> Result<bool, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT DISTINCT c.cwd FROM command_states s
         JOIN conversations c ON c.conversation_id = s.conversation_id
         WHERE s.status IN ('dispatching', 'running')",
    )?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;

    for cwd in rows {
        if matches(Path::new(&cwd?)) {
            return Ok(true);
        }
    }

    Ok(false)
}

#[cfg(test)]
#[path = "folder-run-active-tests.rs"]
mod tests;
