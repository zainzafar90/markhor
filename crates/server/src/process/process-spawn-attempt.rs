use markhor_contract::ids::RunId;
use rusqlite::{Connection, params};

use crate::journal::append::now;
use crate::op_error::OpError;

/* written before spawn; kept until run ends */
pub fn record_spawn_attempt(
    conn: &Connection,
    run_id: RunId,
    boundary: Option<u64>,
) -> Result<(), OpError> {
    let at = now(conn)?;

    if let Some(boundary) = boundary {
        /* a retry replaces the lost attempt's mark */
        conn.execute(
            "INSERT OR REPLACE INTO run_transcript_boundaries (run_id, boundary) VALUES (?1, ?2)",
            params![
                run_id.to_string(),
                i64::try_from(boundary).unwrap_or(i64::MAX)
            ],
        )?;
    }

    conn.execute(
        "INSERT OR IGNORE INTO run_spawns (run_id, attempted_at) VALUES (?1, ?2)",
        params![run_id.to_string(), at],
    )?;

    Ok(())
}

pub fn spawn_attempted(conn: &Connection, run_id: RunId) -> Result<bool, OpError> {
    Ok(conn.query_row(
        "SELECT COUNT(*) > 0 FROM run_spawns WHERE run_id = ?1",
        [run_id.to_string()],
        |row| row.get(0),
    )?)
}

pub fn clear_spawn_attempt(conn: &Connection, run_id: RunId) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM run_spawns WHERE run_id = ?1",
        [run_id.to_string()],
    )?;

    Ok(())
}
