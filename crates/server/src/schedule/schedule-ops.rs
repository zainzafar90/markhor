use std::sync::Arc;

use markhor_contract::reply::ErrorCode;
use markhor_contract::schedule_plan::ScheduleTarget;
use markhor_contract::schedule_task::{
    CreateScheduleTask, MAX_ENABLED_TASKS, ScheduleCreator, ScheduleTaskView,
};
use rusqlite::{Connection, params};

use crate::adapter_select::Adapters;
use crate::journal::append::now as stamp_now;
use crate::op_error::OpError;
use crate::schedule::input::{Checked, TaskFields, check_fields, clean_schedule};
use crate::schedule::task_row::{TaskRow, creator_text, find_task, task_view};
use crate::schedule::time::{next_due, parse_zone};
use crate::store::handle::Store;

pub const WAITING_FOR_OK: &str = "waiting for your OK";

pub fn conflict(message: &str) -> OpError {
    OpError::rejected(ErrorCode::SettingsConflict, message)
}

pub fn ensure_room(conn: &Connection) -> Result<(), OpError> {
    let enabled: u32 = conn.query_row(
        "SELECT COUNT(*) FROM schedule_tasks WHERE enabled = 1",
        [],
        |row| row.get(0),
    )?;

    if enabled >= MAX_ENABLED_TASKS {
        return Err(OpError::invalid(format!(
            "{MAX_ENABLED_TASKS} tasks are already enabled; pause one first"
        )));
    }

    Ok(())
}

pub fn chat_column(target: &ScheduleTarget) -> Option<String> {
    match target {
        ScheduleTarget::Chat { conversation_id } => Some(conversation_id.to_string()),
        ScheduleTarget::NewChat { .. } => None,
    }
}

pub fn first_due(checked: &Checked, now: i64) -> Result<i64, OpError> {
    let zone = parse_zone(&checked.zone_name)?;

    next_due(&checked.fields.schedule, &zone, now, now)?
        .ok_or_else(|| OpError::invalid("that time has already passed"))
}

fn same_request(row: &TaskRow, body: &CreateScheduleTask) -> bool {
    row.name == body.name.trim()
        && row.prompt == body.prompt
        && row.schedule == clean_schedule(body.schedule.clone())
        && row.time_zone == body.time_zone
        && row.target == body.target
        && row.catch_up_minutes == body.catch_up_minutes
        && row.limit_guard_percent == body.limit_guard_percent
}

/* an agent's task is always saved paused */
pub async fn create_task(
    store: &Store,
    adapters: Arc<Adapters>,
    body: CreateScheduleTask,
    creator: ScheduleCreator,
    now: i64,
) -> Result<(ScheduleTaskView, bool), OpError> {
    store
        .write(move |tx| create_in(tx, &adapters, &body, creator, now, None))
        .await
}

pub fn create_in(
    tx: &Connection,
    adapters: &Adapters,
    body: &CreateScheduleTask,
    creator: ScheduleCreator,
    now: i64,
    moved_on_seq: Option<i64>,
) -> Result<(ScheduleTaskView, bool), OpError> {
    if let Some(row) = find_task(tx, body.task_id)? {
        if !same_request(&row, body) {
            return Err(conflict("task_id was already used for a different task"));
        }

        return Ok((task_view(tx, &row)?, true));
    }

    let checked = check_fields(tx, adapters, TaskFields::from(body), now)?;
    let enabled = body.enabled && creator == ScheduleCreator::Person;
    let next = if enabled {
        ensure_room(tx)?;
        Some(first_due(&checked, now)?)
    } else {
        None
    };
    let paused = (creator == ScheduleCreator::Agent).then_some(WAITING_FOR_OK);
    let fields = &checked.fields;

    tx.execute(
        "INSERT INTO schedule_tasks (task_id, name, prompt, schedule, time_zone, target,
             target_conversation_id, enabled, created_by, anchor_at, next_due_at,
             paused_reason, catch_up_minutes, limit_guard_percent, moved_on_seq, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        params![
            body.task_id.to_string(),
            fields.name,
            fields.prompt,
            serde_json::to_string(&fields.schedule)?,
            fields.time_zone,
            serde_json::to_string(&fields.target)?,
            chat_column(&fields.target),
            enabled,
            creator_text(creator),
            now,
            next,
            paused,
            fields.catch_up_minutes,
            fields.limit_guard_percent,
            moved_on_seq,
            stamp_now(tx)?,
        ],
    )?;

    let row = find_task(tx, body.task_id)?
        .ok_or_else(|| OpError::Persistence("created task vanished".to_owned()))?;

    Ok((task_view(tx, &row)?, false))
}
