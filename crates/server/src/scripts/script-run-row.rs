use markhor_contract::ids::ScriptRunId;
use markhor_contract::project_script::ScriptRunStatus;
use rusqlite::{Connection, params};

use crate::journal::append::now;
use crate::op_error::OpError;

/* every write here needs the run still running */
pub fn save_output(
    conn: &Connection,
    run_id: ScriptRunId,
    output: &str,
    truncated: bool,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE script_runs SET output = ?2, output_truncated = ?3
         WHERE run_id = ?1 AND status = 'running'",
        params![run_id.to_string(), output, truncated],
    )?;

    Ok(())
}

/* for crash cleanup at the next boot */
pub fn record_group(
    conn: &Connection,
    run_id: ScriptRunId,
    group: u32,
    marker: &str,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE script_runs SET process_group = ?2, start_marker = ?3
         WHERE run_id = ?1 AND status = 'running'",
        params![run_id.to_string(), group, marker],
    )?;

    Ok(())
}

pub struct Finish<'a> {
    pub status: ScriptRunStatus,
    pub exit_code: Option<i32>,
    pub output: &'a str,
    pub truncated: bool,
}

pub fn finish_run(
    conn: &Connection,
    run_id: ScriptRunId,
    end: &Finish<'_>,
) -> Result<bool, OpError> {
    let changed = conn.execute(
        "UPDATE script_runs SET status = ?2, exit_code = ?3, output = ?4, output_truncated = ?5,
             ended_at = ?6,
             process_group = CASE WHEN ?2 = 'unknown' THEN process_group ELSE NULL END,
             start_marker = CASE WHEN ?2 = 'unknown' THEN start_marker ELSE NULL END
         WHERE run_id = ?1 AND status = 'running'",
        params![
            run_id.to_string(),
            end.status.as_str(),
            end.exit_code,
            end.output,
            end.truncated,
            now(conn)?
        ],
    )?;

    Ok(changed == 1)
}

/* groups a crash left behind */
pub fn leftover_groups(conn: &Connection) -> Result<Vec<(u32, String)>, OpError> {
    let mut statement = conn.prepare(
        "SELECT process_group, start_marker FROM script_runs
         WHERE process_group IS NOT NULL AND start_marker IS NOT NULL",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;

    Ok(rows.collect::<Result<_, _>>()?)
}

/* nothing is still running before boot */
pub fn mark_unknown(conn: &Connection) -> Result<usize, OpError> {
    Ok(conn.execute(
        "UPDATE script_runs SET status = 'unknown', ended_at = ?1
         WHERE status = 'running'",
        params![now(conn)?],
    )?)
}

pub fn forget_group(conn: &Connection, group: u32, marker: &str) -> Result<(), OpError> {
    conn.execute(
        "UPDATE script_runs SET process_group = NULL, start_marker = NULL
         WHERE process_group = ?1 AND start_marker = ?2",
        params![group, marker],
    )?;

    Ok(())
}
