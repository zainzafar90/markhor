use rusqlite::{Connection, params};
use zenro_contract::harness::Harness;

use crate::op_error::OpError;

/* one per harness; a new server replaces it */
pub fn record_shared(
    conn: &Connection,
    harness: Harness,
    process_group: u32,
    start_marker: &str,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT OR REPLACE INTO shared_processes (harness, process_group, start_marker)
         VALUES (?1, ?2, ?3)",
        params![harness.as_str(), process_group, start_marker],
    )?;

    Ok(())
}

pub fn shared_groups(conn: &Connection) -> Result<Vec<(String, u32, String)>, OpError> {
    let mut statement = conn.prepare(
        "SELECT harness, process_group, start_marker FROM shared_processes ORDER BY harness",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;

    Ok(rows.collect::<Result<_, _>>()?)
}

/* never a newer server's row */
pub fn forget_shared(conn: &Connection, group: u32, marker: &str) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM shared_processes WHERE process_group = ?1 AND start_marker = ?2",
        params![group, marker],
    )?;

    Ok(())
}
