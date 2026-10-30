use markhor_contract::harness::Harness;
use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* one row per process, never replaced */
pub fn record_shared(
    conn: &Connection,
    key: &str,
    process_group: u32,
    start_marker: &str,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO shared_processes (harness, process_group, start_marker)
         VALUES (?1, ?2, ?3) ON CONFLICT (process_group, start_marker) DO NOTHING",
        params![key, process_group, start_marker],
    )?;

    Ok(())
}

/* the key an agent's updater is recorded under */
pub fn update_key(harness: Harness) -> String {
    format!("{} update", harness.as_str())
}

pub fn shared_groups(conn: &Connection) -> Result<Vec<(String, u32, String)>, OpError> {
    let mut statement = conn.prepare(
        "SELECT harness, process_group, start_marker FROM shared_processes ORDER BY harness, process_group",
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
