use std::sync::Arc;

use crate::schedule::send::send_claimed;
use crate::schedule::settle::{fail_pending, sync_open_runs};
use crate::server_app::App;
use markhor_contract::ids::ScheduleRunId;
use rusqlite::{Connection, params};

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;
use crate::schedule::claim::Claim;
use crate::schedule::run_row::{RunRow, run_by_id};
use crate::schedule::task_row::{TaskRow, find_task};
use markhor_contract::schedule_plan::Schedule;

pub const FOLDER_BUSY: &str = "folder busy; retrying";

pub const SEND_UNCONFIRMED: &str = "send not confirmed; retrying";

pub fn mark_folder_busy(conn: &Connection, run: ScheduleRunId) -> Result<(), OpError> {
    mark_pending(conn, run, FOLDER_BUSY)
}

pub fn mark_unconfirmed(conn: &Connection, run: ScheduleRunId) -> Result<(), OpError> {
    mark_pending(conn, run, SEND_UNCONFIRMED)
}

fn mark_pending(conn: &Connection, run: ScheduleRunId, reason: &str) -> Result<(), OpError> {
    conn.execute(
        "UPDATE schedule_runs SET reason = ?2 WHERE run_id = ?1 AND state = 'pending'",
        params![run.to_string(), reason],
    )?;

    Ok(())
}

pub fn retry_pending(conn: &Connection, now: i64) -> Result<Vec<Claim>, OpError> {
    let mut query = conn.prepare(
        "SELECT run_id FROM schedule_runs WHERE state = 'pending' AND reason IN (?1, ?2)",
    )?;
    let ids = query
        .query_map([FOLDER_BUSY, SEND_UNCONFIRMED], |row| {
            row.get::<_, String>(0)
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut claims = Vec::new();

    for id in ids {
        let run = run_by_id(conn, parse_uuid(&id)?)?
            .ok_or_else(|| OpError::not_found("pending run disappeared"))?;
        let task = find_task(conn, run.task_id)?
            .ok_or_else(|| OpError::not_found("pending task disappeared"))?;

        if expire_overdue(conn, &task, &run, now)? {
            continue;
        }

        claims.push(Claim {
            task,
            run,
            send: true,
            replayed: false,
            notice: None,
        });
    }

    Ok(claims)
}

pub fn expire_if_overdue(conn: &Connection, run: ScheduleRunId, now: i64) -> Result<bool, OpError> {
    let run =
        run_by_id(conn, run.0)?.ok_or_else(|| OpError::not_found("pending run disappeared"))?;
    let task = find_task(conn, run.task_id)?
        .ok_or_else(|| OpError::not_found("pending task disappeared"))?;

    expire_overdue(conn, &task, &run, now)
}

/* timer slots keep their catch-up deadline */
fn expire_overdue(
    conn: &Connection,
    task: &TaskRow,
    run: &RunRow,
    now: i64,
) -> Result<bool, OpError> {
    let allowed = i64::from(task.catch_up_minutes) * 60;
    let late = now - run.due_at;

    if run.operation.is_some() || matches!(task.schedule, Schedule::Every { .. }) || late <= allowed
    {
        return Ok(false);
    }

    conn.execute(
        "UPDATE schedule_runs SET state = 'missed', reason = ?2, ended_at = ?3
         WHERE run_id = ?1 AND state = 'pending'",
        params![
            run.run_id.to_string(),
            format!("late by {} min", late / 60),
            now
        ],
    )?;

    Ok(true)
}

pub async fn recover(app: &Arc<App>) -> Result<(), OpError> {
    let now = crate::schedule::timer::clock_now(app)?;
    let (failed, settled, retries) = app
        .store
        .write(move |tx| {
            Ok((
                fail_pending(tx, "server restarted")?,
                sync_open_runs(tx)?,
                crate::schedule::pending::retry_pending(tx, now)?,
            ))
        })
        .await?;

    for claim in retries {
        tokio::spawn(send_claimed(app.clone(), claim));
    }

    if failed + settled > 0 {
        tracing::info!(failed, settled, "settled scheduled runs at boot");
    }

    Ok(())
}

#[cfg(test)]
#[path = "schedule-pending-tests.rs"]
mod tests;
