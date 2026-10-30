use markhor_contract::ids::{ConversationId, ProjectId, ScriptRunId};
use markhor_contract::project_script::{ProjectScript, ScriptRun, ScriptRunStatus, ScriptTrigger};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

const RUN_COLUMNS: &str = "run_id, conversation_id, name, command, trigger, status, exit_code,
    output, output_truncated, started_at, ended_at";

pub fn load_scripts(conn: &Connection, project: ProjectId) -> Result<Vec<ProjectScript>, OpError> {
    let mut statement = conn.prepare(
        "SELECT name, command, timeout_secs FROM project_scripts
         WHERE project_id = ?1 ORDER BY position",
    )?;
    let rows = statement.query_map(params![project.to_string()], |row| {
        Ok(ProjectScript {
            name: row.get(0)?,
            command: row.get(1)?,
            timeout_secs: row.get(2)?,
        })
    })?;

    Ok(rows.collect::<Result<_, _>>()?)
}

/* never commits; the caller owns the transaction */
pub fn replace_scripts(
    conn: &Connection,
    project: ProjectId,
    scripts: &[ProjectScript],
) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM project_scripts WHERE project_id = ?1",
        params![project.to_string()],
    )?;

    for (position, script) in scripts.iter().enumerate() {
        conn.execute(
            "INSERT INTO project_scripts (project_id, position, name, command, timeout_secs)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                project.to_string(),
                position,
                script.name,
                script.command,
                script.timeout_secs
            ],
        )?;
    }

    Ok(())
}

pub fn insert_run(
    conn: &Connection,
    run_id: ScriptRunId,
    conversation: ConversationId,
    script: &ProjectScript,
    trigger: ScriptTrigger,
    at: &str,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO script_runs (run_id, conversation_id, name, command, trigger, status,
             started_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 'running', ?6)",
        params![
            run_id.to_string(),
            conversation.to_string(),
            script.name,
            script.command,
            trigger.as_str(),
            at
        ],
    )?;

    Ok(())
}

pub fn is_running(
    conn: &Connection,
    conversation: ConversationId,
    name: &str,
) -> Result<bool, OpError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM script_runs
         WHERE conversation_id = ?1 AND name = ?2 AND status = 'running')",
        params![conversation.to_string(), name],
        |row| row.get(0),
    )?)
}

pub fn find_run(conn: &Connection, run_id: ScriptRunId) -> Result<Option<ScriptRun>, OpError> {
    let row = conn
        .query_row(
            &format!("SELECT {RUN_COLUMNS} FROM script_runs WHERE run_id = ?1"),
            params![run_id.to_string()],
            run_row,
        )
        .optional()?;

    row.transpose()
}

/* the newest run per script name */
pub fn latest_runs(
    conn: &Connection,
    conversation: ConversationId,
) -> Result<Vec<ScriptRun>, OpError> {
    let mut statement = conn.prepare(&format!(
        "SELECT {RUN_COLUMNS} FROM script_runs r WHERE r.conversation_id = ?1
         AND r.rowid = (SELECT MAX(s.rowid) FROM script_runs s
             WHERE s.conversation_id = r.conversation_id AND s.name = r.name)
         ORDER BY r.started_at, r.name"
    ))?;
    let rows = statement.query_map(params![conversation.to_string()], run_row)?;

    rows.map(|row| row?).collect()
}

fn enum_text<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, OpError> {
    Ok(serde_json::from_value(serde_json::Value::String(
        text.to_owned(),
    ))?)
}

/* inner error: stored text that does not parse */
fn run_row(row: &Row<'_>) -> rusqlite::Result<Result<ScriptRun, OpError>> {
    let run_id: String = row.get(0)?;
    let conversation: String = row.get(1)?;
    let trigger: String = row.get(4)?;
    let status: String = row.get(5)?;
    let name: String = row.get(2)?;
    let command: String = row.get(3)?;
    let exit_code: Option<i32> = row.get(6)?;
    let output: String = row.get(7)?;
    let output_truncated: bool = row.get(8)?;
    let started_at: String = row.get(9)?;
    let ended_at: Option<String> = row.get(10)?;

    Ok(parse_uuid(&run_id).and_then(|run_id| {
        Ok(ScriptRun {
            run_id: ScriptRunId(run_id),
            conversation_id: ConversationId(parse_uuid(&conversation)?),
            name,
            command,
            trigger: enum_text::<ScriptTrigger>(&trigger)?,
            status: enum_text::<ScriptRunStatus>(&status)?,
            exit_code,
            output,
            output_truncated,
            started_at,
            ended_at,
        })
    }))
}
