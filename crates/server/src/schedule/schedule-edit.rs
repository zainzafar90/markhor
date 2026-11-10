use std::sync::Arc;

use markhor_contract::ids::ScheduleTaskId;
use markhor_contract::schedule_task::{ScheduleTaskView, SetScheduleEnabled, UpdateScheduleTask};
use rusqlite::{Connection, Transaction, params};

use crate::adapter_select::Adapters;
use crate::op_error::OpError;
use crate::schedule::input::{TaskFields, check_fields};
use crate::schedule::ops::{chat_column, conflict, ensure_room, first_due};
use crate::schedule::task_row::{TaskRow, find_task, task_view};
use crate::schedule::time::{next_due, parse_zone};
use crate::store::handle::Store;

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

/* a person's act, never an agent's */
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

/* runs go with the task */
pub fn delete_in(tx: &Transaction<'_>, task_id: ScheduleTaskId) -> Result<(), OpError> {
    let id = task_id.to_string();

    tx.execute("DELETE FROM schedule_runs WHERE task_id = ?1", [&id])?;
    tx.execute("DELETE FROM schedule_tasks WHERE task_id = ?1", [&id])?;

    Ok(())
}

pub async fn delete_task(store: &Store, task_id: ScheduleTaskId) -> Result<(), OpError> {
    store.write(move |tx| delete_in(tx, task_id)).await
}
