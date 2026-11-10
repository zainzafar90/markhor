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
        "INSERT INTO owned_processes (process_group, start_marker, kind, owner)
         SELECT ?2, ?3, 'script', run_id FROM script_runs
         WHERE run_id = ?1 AND status = 'running'
         ON CONFLICT (process_group, start_marker) DO NOTHING",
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
             ended_at = ?6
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

    /* unknown: the next boot still owns it */
    if changed == 1 && end.status != ScriptRunStatus::Unknown {
        conn.execute(
            "DELETE FROM owned_processes WHERE kind = 'script' AND owner = ?1",
            params![run_id.to_string()],
        )?;
    }

    Ok(changed == 1)
}

/* nothing is still running before boot */
pub fn mark_unknown(conn: &Connection) -> Result<usize, OpError> {
    Ok(conn.execute(
        "UPDATE script_runs SET status = 'unknown', ended_at = ?1
         WHERE status = 'running'",
        params![now(conn)?],
    )?)
}
