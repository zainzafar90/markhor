use markhor_contract::ids::RunId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::active::active_statuses;
use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedProcess {
    pub run_id: RunId,
    pub process_group: u32,
    pub start_marker: String,
}

/* only while the run is unfinished */
pub fn record_process(conn: &Connection, owned: &OwnedProcess) -> Result<bool, OpError> {
    let recorded = conn.execute(
        concat!(
            "INSERT INTO run_processes (run_id, process_group, start_marker)
         SELECT ?1, ?2, ?3 FROM command_states
         WHERE run_id = ?1 AND status IN ",
            active_statuses!(),
            "
         ON CONFLICT(run_id) DO NOTHING"
        ),
        params![
            owned.run_id.to_string(),
            owned.process_group,
            owned.start_marker
        ],
    )?;

    Ok(recorded == 1)
}

pub fn replace_process(conn: &Connection, owned: &OwnedProcess) -> Result<bool, OpError> {
    let recorded = conn.execute(
        concat!(
            "INSERT INTO run_processes (run_id, process_group, start_marker)
         SELECT ?1, ?2, ?3 FROM command_states
         WHERE run_id = ?1 AND status IN ",
            active_statuses!(),
            "
         ON CONFLICT(run_id) DO UPDATE SET process_group = excluded.process_group,
             start_marker = excluded.start_marker"
        ),
        params![
            owned.run_id.to_string(),
            owned.process_group,
            owned.start_marker
        ],
    )?;

    Ok(recorded == 1)
}

pub fn current_process(conn: &Connection, run_id: RunId) -> Result<Option<OwnedProcess>, OpError> {
    Ok(conn
        .query_row(
            "SELECT process_group, start_marker FROM run_processes WHERE run_id = ?1",
            [run_id.to_string()],
            |row| {
                Ok(OwnedProcess {
                    run_id,
                    process_group: row.get(0)?,
                    start_marker: row.get(1)?,
                })
            },
        )
        .optional()?)
}

pub fn clear_process(conn: &Connection, run_id: RunId) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM run_processes WHERE run_id = ?1",
        params![run_id.to_string()],
    )?;

    Ok(())
}

/* settled runs too: a row outlives its run until the group is gone */
pub fn recorded_processes(conn: &Connection) -> Result<Vec<OwnedProcess>, OpError> {
    let mut statement = conn
        .prepare("SELECT run_id, process_group, start_marker FROM run_processes ORDER BY run_id")?;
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

/* the group is confirmed gone, whoever owned it */
pub fn forget_process(conn: &Connection, group: u32, marker: &str) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM run_processes WHERE process_group = ?1 AND start_marker = ?2",
        params![group, marker],
    )?;

    Ok(())
}
