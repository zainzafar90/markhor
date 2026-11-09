use markhor_contract::ids::ScheduleTaskId;
use markhor_contract::schedule_plan::{Schedule, ScheduleTarget};
use markhor_contract::schedule_task::{ScheduleCreator, ScheduleTaskView};
use markhor_contract::usage_limits::rfc3339_from_unix;
use rusqlite::{Connection, OptionalExtension, Row};

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;
use crate::schedule::run_row::{last_run, live_run_view};

pub const TASK_COLUMNS: &str = "task_id, name, prompt, schedule, time_zone, target, enabled,
    created_by, version, anchor_at, next_due_at, paused_reason, catch_up_minutes,
    limit_guard_percent, moved_on_seq, created_at";

#[derive(Debug, Clone)]
pub struct TaskRow {
    pub task_id: ScheduleTaskId,
    pub name: String,
    pub prompt: String,
    pub schedule: Schedule,
    pub time_zone: String,
    pub target: ScheduleTarget,
    pub enabled: bool,
    pub created_by: ScheduleCreator,
    pub version: u64,
    pub anchor_at: i64,
    pub next_due_at: Option<i64>,
    pub paused_reason: Option<String>,
    pub catch_up_minutes: u32,
    pub limit_guard_percent: u32,
    pub moved_on_seq: Option<i64>,
    pub created_at: String,
}

/* the columns as stored, before they are checked */
struct RawTask {
    task_id: String,
    name: String,
    prompt: String,
    schedule: String,
    time_zone: String,
    target: String,
    enabled: bool,
    created_by: String,
    version: i64,
    anchor_at: i64,
    next_due_at: Option<i64>,
    paused_reason: Option<String>,
    catch_up_minutes: i64,
    limit_guard_percent: i64,
    moved_on_seq: Option<i64>,
    created_at: String,
}

fn read_raw(row: &Row<'_>) -> rusqlite::Result<RawTask> {
    Ok(RawTask {
        task_id: row.get(0)?,
        name: row.get(1)?,
        prompt: row.get(2)?,
        schedule: row.get(3)?,
        time_zone: row.get(4)?,
        target: row.get(5)?,
        enabled: row.get(6)?,
        created_by: row.get(7)?,
        version: row.get(8)?,
        anchor_at: row.get(9)?,
        next_due_at: row.get(10)?,
        paused_reason: row.get(11)?,
        catch_up_minutes: row.get(12)?,
        limit_guard_percent: row.get(13)?,
        moved_on_seq: row.get(14)?,
        created_at: row.get(15)?,
    })
}

pub fn creator_text(creator: ScheduleCreator) -> &'static str {
    match creator {
        ScheduleCreator::Person => "person",
        ScheduleCreator::Agent => "agent",
    }
}

fn parse_creator(text: &str) -> Result<ScheduleCreator, OpError> {
    match text {
        "person" => Ok(ScheduleCreator::Person),
        "agent" => Ok(ScheduleCreator::Agent),
        other => Err(OpError::Persistence(format!(
            "stored task creator {other} is unknown"
        ))),
    }
}

fn small(value: i64, what: &str) -> Result<u32, OpError> {
    u32::try_from(value)
        .map_err(|_| OpError::Persistence(format!("stored task {what} {value} is out of range")))
}

fn into_task(raw: RawTask) -> Result<TaskRow, OpError> {
    Ok(TaskRow {
        task_id: ScheduleTaskId(parse_uuid(&raw.task_id)?),
        name: raw.name,
        prompt: raw.prompt,
        schedule: serde_json::from_str(&raw.schedule)?,
        time_zone: raw.time_zone,
        target: serde_json::from_str(&raw.target)?,
        enabled: raw.enabled,
        created_by: parse_creator(&raw.created_by)?,
        version: u64::try_from(raw.version)
            .map_err(|_| OpError::Persistence("stored task version is negative".to_owned()))?,
        anchor_at: raw.anchor_at,
        next_due_at: raw.next_due_at,
        paused_reason: raw.paused_reason,
        catch_up_minutes: small(raw.catch_up_minutes, "catch-up")?,
        limit_guard_percent: small(raw.limit_guard_percent, "limit guard")?,
        moved_on_seq: raw.moved_on_seq,
        created_at: raw.created_at,
    })
}

pub fn find_task(conn: &Connection, id: ScheduleTaskId) -> Result<Option<TaskRow>, OpError> {
    let sql = format!("SELECT {TASK_COLUMNS} FROM schedule_tasks WHERE task_id = ?1");
    let raw = conn
        .query_row(&sql, [id.to_string()], read_raw)
        .optional()?;

    raw.map(into_task).transpose()
}

/* one waiting resume per ended turn, any device */
pub fn open_resume(
    conn: &Connection,
    chat: String,
    turn_seq: i64,
) -> Result<Option<TaskRow>, OpError> {
    let sql = format!(
        "SELECT {TASK_COLUMNS} FROM schedule_tasks
         WHERE target_conversation_id = ?1 AND moved_on_seq = ?2 AND enabled = 1"
    );
    let raw = conn
        .query_row(&sql, rusqlite::params![chat, turn_seq], read_raw)
        .optional()?;

    raw.map(into_task).transpose()
}

pub fn all_tasks(conn: &Connection) -> Result<Vec<TaskRow>, OpError> {
    let sql = format!("SELECT {TASK_COLUMNS} FROM schedule_tasks ORDER BY created_at, task_id");
    let mut statement = conn.prepare_cached(&sql)?;
    let rows = statement.query_map([], read_raw)?;

    rows.map(|raw| into_task(raw?)).collect()
}

fn stamp(seconds: i64) -> Result<String, OpError> {
    rfc3339_from_unix(seconds)
        .ok_or_else(|| OpError::Persistence(format!("stored time {seconds} is out of range")))
}

pub fn task_view(conn: &Connection, row: &TaskRow) -> Result<ScheduleTaskView, OpError> {
    let last = last_run(conn, row.task_id)?;

    Ok(ScheduleTaskView {
        task_id: row.task_id,
        name: row.name.clone(),
        prompt: row.prompt.clone(),
        schedule: row.schedule.clone(),
        time_zone: row.time_zone.clone(),
        target: row.target.clone(),
        enabled: row.enabled,
        created_by: row.created_by,
        version: row.version,
        next_due_at: row.next_due_at.map(stamp).transpose()?,
        paused_reason: row.paused_reason.clone(),
        catch_up_minutes: row.catch_up_minutes,
        limit_guard_percent: row.limit_guard_percent,
        moved_on_seq: row.moved_on_seq,
        created_at: row.created_at.clone(),
        last_run: last
            .as_ref()
            .map(|run| live_run_view(conn, run))
            .transpose()?,
    })
}
