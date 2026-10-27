use std::path::Path;

use rusqlite::Connection;

use crate::command::active::active_statuses;
use crate::dispatch::folder_identity::folder_identity;
use crate::op_error::OpError;

/* same folder, a parent or a child; whole path parts only */
pub fn run_active_sharing_folder(conn: &Connection, folder: &Path) -> Result<bool, OpError> {
    sharing_folder(conn, RUNNING_CWDS, &folder_identity(folder)?)
}

/* a running command or a recorded warm process; parking alone is no run */
pub fn run_or_warm_sharing_identity(conn: &Connection, identity: &Path) -> Result<bool, OpError> {
    Ok(sharing_folder(conn, RUNNING_CWDS, identity)? || sharing_folder(conn, WARM_CWDS, identity)?)
}

fn sharing_folder(conn: &Connection, sql: &str, identity: &Path) -> Result<bool, OpError> {
    cwds_match(conn, sql, |cwd| {
        Ok(shares_folder(identity, &folder_identity(cwd)?))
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

const RUNNING_CWDS: &str = concat!(
    "SELECT DISTINCT c.cwd FROM command_states s
     JOIN conversations c ON c.conversation_id = s.conversation_id
     WHERE s.status IN ",
    active_statuses!()
);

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
