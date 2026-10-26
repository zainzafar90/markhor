use std::path::Path;

use rusqlite::Connection;

use crate::dispatch::folder_identity::folder_identity;
use crate::op_error::OpError;

/* any chat on this folder has a dispatching or running command */
pub fn run_active_in_folder(conn: &Connection, folder: &str) -> Result<bool, OpError> {
    run_active_sharing_folder(conn, Path::new(folder))
}

/* same folder, a parent or a child; whole path parts only */
pub fn run_active_sharing_folder(conn: &Connection, folder: &Path) -> Result<bool, OpError> {
    let folder = folder_identity(folder)?;

    cwds_match(conn, RUNNING_CWDS, |cwd| {
        Ok(shares_folder(&folder, &folder_identity(cwd)?))
    })
}

/* a recorded warm process; parking alone is no run */
pub fn warm_owner_in_folder(conn: &Connection, folder: &str) -> Result<bool, OpError> {
    let folder = folder_identity(Path::new(folder))?;

    cwds_match(conn, WARM_CWDS, |cwd| {
        Ok(shares_folder(&folder, &folder_identity(cwd)?))
    })
}

/* the folder itself or a child; never a parent */
pub fn run_active_within(conn: &Connection, folder: &Path) -> Result<bool, OpError> {
    cwds_match(conn, RUNNING_CWDS, |cwd| Ok(cwd.starts_with(folder)))
}

/* by whole path parts, so /a/app never matches /a/app-two */
pub fn shares_folder(left: &Path, right: &Path) -> bool {
    left.starts_with(right) || right.starts_with(left)
}

const RUNNING_CWDS: &str = "SELECT DISTINCT c.cwd FROM command_states s
     JOIN conversations c ON c.conversation_id = s.conversation_id
     WHERE s.status IN ('dispatching', 'running')";

const WARM_CWDS: &str = "SELECT DISTINCT c.cwd FROM warm_processes w
     JOIN conversations c ON c.conversation_id = w.conversation_id";

fn cwds_match(
    conn: &Connection,
    sql: &str,
    matches: impl Fn(&Path) -> Result<bool, OpError>,
) -> Result<bool, OpError> {
    let mut statement = conn.prepare_cached(sql)?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;

    for cwd in rows {
        if matches(Path::new(&cwd?))? {
            return Ok(true);
        }
    }

    Ok(false)
}

#[cfg(test)]
#[path = "folder-run-active-tests.rs"]
mod tests;
