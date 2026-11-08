use markhor_contract::ids::{CommandId, ConversationId, ScheduleRunId, ScheduleTaskId};
use markhor_contract::schedule_run::{ScheduleRunState, ScheduleRunView};
use markhor_contract::schedule_task::MAX_RUNS_KEPT;
use markhor_contract::usage_limits::rfc3339_from_unix;
use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

const RUN_COLUMNS: &str =
    "run_id, task_id, due_at, state, reason, conversation_id, command_id, ended_at, operation_id";

#[derive(Debug, Clone)]
pub struct RunRow {
    pub run_id: ScheduleRunId,
    pub task_id: ScheduleTaskId,
    pub due_at: i64,
    pub state: ScheduleRunState,
    pub reason: Option<String>,
    pub conversation_id: Option<ConversationId>,
    pub command_id: Option<CommandId>,
    pub ended_at: Option<i64>,
    /* set for Run now clicks, not timer slots */
    pub operation: Option<Uuid>,
}

type RawRun = (
    String,
    String,
    i64,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<String>,
);

fn read_raw(row: &Row<'_>) -> rusqlite::Result<RawRun> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
        row.get(7)?,
        row.get(8)?,
    ))
}

fn into_row(raw: RawRun) -> Result<RunRow, OpError> {
    let (run_id, task_id, due_at, state, reason, conversation_id, command_id, ended_at, operation) =
        raw;
    let state = ScheduleRunState::parse(&state)
        .ok_or_else(|| OpError::Persistence(format!("stored run state {state} is unknown")))?;

    Ok(RunRow {
        run_id: ScheduleRunId(parse_uuid(&run_id)?),
        task_id: ScheduleTaskId(parse_uuid(&task_id)?),
        due_at,
        state,
        reason,
        conversation_id: conversation_id
            .map(|id| parse_uuid(&id).map(ConversationId))
            .transpose()?,
        command_id: command_id
            .map(|id| parse_uuid(&id).map(CommandId))
            .transpose()?,
        ended_at,
        operation: operation.map(|id| parse_uuid(&id)).transpose()?,
    })
}

fn stamp(seconds: i64) -> Result<String, OpError> {
    rfc3339_from_unix(seconds)
        .ok_or_else(|| OpError::Persistence(format!("stored time {seconds} is out of range")))
}

pub fn run_view(row: &RunRow) -> Result<ScheduleRunView, OpError> {
    Ok(ScheduleRunView {
        run_id: row.run_id,
        task_id: row.task_id,
        due_at: stamp(row.due_at)?,
        state: row.state,
        reason: row.reason.clone(),
        conversation_id: row.conversation_id,
        command_id: row.command_id,
        ended_at: row.ended_at.map(stamp).transpose()?,
    })
}

pub const WAITING_FOR_YOU: &str = "waiting for you";

/* a running turn stopped at an approval is not busy */
pub fn live_run_view(conn: &Connection, row: &RunRow) -> Result<ScheduleRunView, OpError> {
    let mut view = run_view(row)?;

    if let (ScheduleRunState::Running, None, Some(command)) =
        (row.state, row.reason.as_ref(), row.command_id)
    {
        let waiting: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM approvals WHERE command_id = ?1 AND status = 'pending')",
            [command.to_string()],
            |found| found.get(0),
        )?;

        if waiting {
            view.reason = Some(WAITING_FOR_YOU.to_owned());
        }
    }

    Ok(view)
}

pub fn last_run(conn: &Connection, task_id: ScheduleTaskId) -> Result<Option<RunRow>, OpError> {
    let sql = format!(
        "SELECT {RUN_COLUMNS} FROM schedule_runs WHERE task_id = ?1 ORDER BY due_at DESC LIMIT 1"
    );
    let raw = conn
        .query_row(&sql, params![task_id.to_string()], read_raw)
        .optional()?;

    raw.map(into_row).transpose()
}

pub fn run_by_id(conn: &Connection, run_id: Uuid) -> Result<Option<RunRow>, OpError> {
    let sql = format!("SELECT {RUN_COLUMNS} FROM schedule_runs WHERE run_id = ?1");
    let raw = conn
        .query_row(&sql, params![run_id.to_string()], read_raw)
        .optional()?;

    raw.map(into_row).transpose()
}

pub fn run_of_operation(
    conn: &Connection,
    task_id: ScheduleTaskId,
    operation: Uuid,
) -> Result<Option<RunRow>, OpError> {
    let sql =
        format!("SELECT {RUN_COLUMNS} FROM schedule_runs WHERE task_id = ?1 AND operation_id = ?2");
    let raw = conn
        .query_row(
            &sql,
            params![task_id.to_string(), operation.to_string()],
            read_raw,
        )
        .optional()?;

    raw.map(into_row).transpose()
}

pub fn list_runs(
    conn: &Connection,
    task_id: ScheduleTaskId,
    limit: u32,
) -> Result<Vec<RunRow>, OpError> {
    let sql = format!(
        "SELECT {RUN_COLUMNS} FROM schedule_runs WHERE task_id = ?1
         ORDER BY due_at DESC LIMIT ?2"
    );
    let mut statement = conn.prepare_cached(&sql)?;
    let rows = statement.query_map(params![task_id.to_string(), limit], read_raw)?;

    rows.map(|raw| into_row(raw?)).collect()
}

/* open runs and live worktree owners never pruned */
pub fn prune_runs(conn: &Connection, task_id: ScheduleTaskId, _now: i64) -> Result<(), OpError> {
    /* retries need their original click receipt */
    conn.execute(
        "DELETE FROM schedule_runs WHERE task_id = ?1 AND ended_at IS NOT NULL
         AND operation_id IS NULL
         AND NOT EXISTS (SELECT 1 FROM worktrees w
                         WHERE w.conversation_id = schedule_runs.conversation_id
                           AND w.state <> 'removed')
         AND due_at < (SELECT due_at FROM schedule_runs WHERE task_id = ?1
                       ORDER BY due_at DESC LIMIT 1 OFFSET ?2)",
        params![task_id.to_string(), MAX_RUNS_KEPT - 1],
    )?;

    Ok(())
}
