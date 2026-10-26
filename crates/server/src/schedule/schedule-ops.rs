use std::sync::Arc;

use rusqlite::{Connection, params};
use zenro_contract::ids::ScheduleTaskId;
use zenro_contract::reply::ErrorCode;
use zenro_contract::schedule_plan::ScheduleTarget;
use zenro_contract::schedule_task::{
    CreateScheduleTask, MAX_ENABLED_TASKS, ScheduleCreator, ScheduleTaskView, SetScheduleEnabled,
    UpdateScheduleTask,
};

use crate::adapter_select::Adapters;
use crate::journal::append::now as stamp_now;
use crate::op_error::OpError;
use crate::schedule::input::{Checked, TaskFields, check_fields, clean_schedule};
use crate::schedule::task_row::{TaskRow, creator_text, find_task, task_view};
use crate::schedule::time::{next_due, parse_zone};
use crate::store::handle::Store;

pub const WAITING_FOR_OK: &str = "waiting for your OK";

fn conflict(message: &str) -> OpError {
    OpError::rejected(ErrorCode::SettingsConflict, message)
}

fn ensure_room(conn: &Connection) -> Result<(), OpError> {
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

fn chat_column(target: &ScheduleTarget) -> Option<String> {
    match target {
        ScheduleTarget::Chat { conversation_id } => Some(conversation_id.to_string()),
        ScheduleTarget::NewChat { .. } => None,
    }
}

fn first_due(checked: &Checked, now: i64) -> Result<i64, OpError> {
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

/* the transaction body; a resume task also carries the seq it waits on */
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

fn load_versioned(
    conn: &Connection,
    task_id: ScheduleTaskId,
    expected: u64,
) -> Result<TaskRow, OpError> {
    let row = find_task(conn, task_id)?.ok_or_else(|| OpError::not_found("task not found"))?;

    if row.version != expected {
        return Err(conflict("changed on another device; reload the task"));
    }

    Ok(row)
}

pub async fn update_task(
    store: &Store,
    adapters: Arc<Adapters>,
    task_id: ScheduleTaskId,
    body: UpdateScheduleTask,
    now: i64,
) -> Result<ScheduleTaskView, OpError> {
    store
        .write(move |tx| {
            let row = load_versioned(tx, task_id, body.expected_version)?;
            let checked = check_fields(tx, &adapters, TaskFields::from(&body), now)?;
            let next = if row.enabled {
                Some(first_due(&checked, now)?)
            } else {
                None
            };
            let fields = &checked.fields;

            tx.execute(
                "UPDATE schedule_tasks SET name = ?2, prompt = ?3, schedule = ?4, time_zone = ?5,
                     target = ?6, target_conversation_id = ?7, catch_up_minutes = ?8,
                     limit_guard_percent = ?9, anchor_at = ?10, next_due_at = ?11,
                     version = version + 1
                 WHERE task_id = ?1",
                params![
                    task_id.to_string(),
                    fields.name,
                    fields.prompt,
                    serde_json::to_string(&fields.schedule)?,
                    fields.time_zone,
                    serde_json::to_string(&fields.target)?,
                    chat_column(&fields.target),
                    fields.catch_up_minutes,
                    fields.limit_guard_percent,
                    now,
                    next,
                ],
            )?;

            let fresh = find_task(tx, task_id)?
                .ok_or_else(|| OpError::Persistence("updated task vanished".to_owned()))?;

            task_view(tx, &fresh)
        })
        .await
}

/* a person's act; the agent surface never reaches this */
pub async fn set_enabled(
    store: &Store,
    task_id: ScheduleTaskId,
    body: SetScheduleEnabled,
    now: i64,
) -> Result<ScheduleTaskView, OpError> {
    store
        .write(move |tx| {
            let row =
                find_task(tx, task_id)?.ok_or_else(|| OpError::not_found("task not found"))?;

            if row.enabled == body.enabled {
                return task_view(tx, &row);
            }

            let row = load_versioned(tx, task_id, body.expected_version)?;
            let next =
                if body.enabled {
                    ensure_room(tx)?;
                    let zone = parse_zone(&row.time_zone)?;

                    Some(next_due(&row.schedule, &zone, now, now)?.ok_or_else(|| {
                        OpError::invalid("that time has passed; edit the time first")
                    })?)
                } else {
                    None
                };

            tx.execute(
                "UPDATE schedule_tasks SET enabled = ?2, next_due_at = ?3, anchor_at = ?4,
                     paused_reason = NULL, version = version + 1
                 WHERE task_id = ?1",
                params![task_id.to_string(), body.enabled, next, now],
            )?;

            let fresh = find_task(tx, task_id)?
                .ok_or_else(|| OpError::Persistence("task vanished".to_owned()))?;

            task_view(tx, &fresh)
        })
        .await
}

/* past runs' chats stay; only the run rows go */
pub async fn delete_task(store: &Store, task_id: ScheduleTaskId) -> Result<(), OpError> {
    store
        .write(move |tx| {
            let id = task_id.to_string();

            tx.execute("DELETE FROM schedule_runs WHERE task_id = ?1", [&id])?;
            tx.execute("DELETE FROM schedule_tasks WHERE task_id = ?1", [&id])?;

            Ok(())
        })
        .await
}
