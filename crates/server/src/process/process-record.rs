use rusqlite::{Connection, params};
use zenro_contract::ids::RunId;

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedProcess {
    pub run_id: RunId,
    pub process_group: u32,
    pub start_marker: String,
}

/* only while the run is still dispatching */
pub fn record_process(conn: &Connection, owned: &OwnedProcess) -> Result<bool, OpError> {
    let recorded = conn.execute(
        "INSERT INTO run_processes (run_id, process_group, start_marker)
         SELECT ?1, ?2, ?3 FROM command_states
         WHERE run_id = ?1 AND status IN ('dispatching', 'running')",
        params![
            owned.run_id.to_string(),
            owned.process_group,
            owned.start_marker
        ],
    )?;

    Ok(recorded == 1)
}

pub fn clear_process(conn: &Connection, run_id: RunId) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM run_processes WHERE run_id = ?1",
        params![run_id.to_string()],
    )?;

    Ok(())
}

pub fn unfinished_processes(conn: &Connection) -> Result<Vec<OwnedProcess>, OpError> {
    let mut statement = conn.prepare(
        "SELECT p.run_id, p.process_group, p.start_marker FROM run_processes p
         JOIN command_states s ON s.run_id = p.run_id
         WHERE s.status IN ('dispatching', 'running') ORDER BY p.run_id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, u32>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let mut owned = Vec::new();

    for row in rows {
        let (run_id, process_group, start_marker) = row?;

        owned.push(OwnedProcess {
            run_id: RunId(parse_uuid(&run_id)?),
            process_group,
            start_marker,
        });
    }

    Ok(owned)
}
