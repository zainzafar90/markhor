use rusqlite::{Connection, params};
use uuid::Uuid;
use zenro_contract::ids::ScheduleTaskId;
use zenro_contract::schedule_run::ScheduleRunState;

use crate::op_error::OpError;
use crate::schedule::fire_plan::{Plan, plan_fire};
use crate::schedule::notice::once_a_day;
use crate::schedule::ops::WAITING_FOR_OK;
use crate::schedule::run_row::{RunRow, prune_runs, run_at, run_of_operation};
use crate::schedule::task_row::{TaskRow, find_task};
use crate::schedule::verdict::{Verdict, insert_run, verdict_for};

/* clicks in one second that can each hold a run */
const MANUAL_SLOTS: u32 = 120;

#[derive(Clone)]
pub struct Claim {
    pub task: TaskRow,
    pub run: RunRow,
    pub send: bool,
    pub replayed: bool,
    pub notice: Option<String>,
}

fn finish_claim(
    conn: &Connection,
    task: &TaskRow,
    due_at: i64,
    now: i64,
    verdict: Verdict,
    operation: Option<Uuid>,
) -> Result<Option<Claim>, OpError> {
    let notify = operation.is_none();

    if !insert_run(conn, task, due_at, now, &verdict, operation)? {
        return Ok(None);
    }

    let run = run_at(conn, task.task_id, due_at)?
        .ok_or_else(|| OpError::Persistence("claimed run vanished".to_owned()))?;
    let notice = match &verdict {
        Verdict::End(state, reason) if notify => {
            notice_once_a_day(conn, task, *state, reason, now)?
        }
        _ => None,
    };

    prune_runs(conn, task.task_id, now)?;

    Ok(Some(Claim {
        task: task.clone(),
        run,
        send: matches!(verdict, Verdict::Send),
        replayed: false,
        notice,
    }))
}

fn notice_once_a_day(
    conn: &Connection,
    task: &TaskRow,
    state: ScheduleRunState,
    reason: &str,
    now: i64,
) -> Result<Option<String>, OpError> {
    if !once_a_day(conn, task.task_id, now)? {
        return Ok(None);
    }

    let verb = if state == ScheduleRunState::Missed {
        "Missed"
    } else {
        "Skipped"
    };

    Ok(Some(format!("{verb}: {reason}")))
}

pub fn claim_timer(
    conn: &Connection,
    task_id: ScheduleTaskId,
    expected_next: i64,
    now: i64,
) -> Result<Option<Claim>, OpError> {
    let Some(task) = find_task(conn, task_id)? else {
        return Ok(None);
    };

    if !task.enabled || task.next_due_at != Some(expected_next) {
        return Ok(None);
    }

    let (due, next, miss) = match plan_fire(&task, now)? {
        Plan::Fire { due, next } => (due, next, None),
        Plan::Miss {
            due,
            late_minutes,
            next,
        } => (due, next, Some(format!("late by {late_minutes} min"))),
    };
    let ended = next
        .is_none()
        .then_some(if miss.is_some() { "missed" } else { "ran once" });
    let moved = conn.execute(
        "UPDATE schedule_tasks SET next_due_at = ?3, enabled = ?4, paused_reason = ?5
         WHERE task_id = ?1 AND next_due_at = ?2",
        params![
            task_id.to_string(),
            expected_next,
            next,
            next.is_some(),
            ended
        ],
    )?;

    if moved != 1 {
        return Ok(None);
    }

    let verdict = match miss {
        Some(reason) => Verdict::End(ScheduleRunState::Missed, reason),
        None => verdict_for(conn, &task, now)?,
    };

    finish_claim(conn, &task, due, now, verdict, None)
}

/* a retry of the same operation replays; another operation never aliases it */
pub fn claim_manual(
    conn: &Connection,
    task_id: ScheduleTaskId,
    now: i64,
    operation: Uuid,
) -> Result<Claim, OpError> {
    let task = find_task(conn, task_id)?.ok_or_else(|| OpError::not_found("task not found"))?;

    if task.paused_reason.as_deref() == Some(WAITING_FOR_OK) {
        return Err(OpError::invalid("enable this task before running it"));
    }

    if let Some(run) = run_of_operation(conn, task_id, operation)? {
        return Ok(replayed(task, run));
    }

    let verdict = verdict_for(conn, &task, now)?;
    let mut due = now;

    /* the second is taken by a timer or another click: take the next */
    for _ in 0..MANUAL_SLOTS {
        let verdict = verdict.clone();

        if let Some(claim) = finish_claim(conn, &task, due, now, verdict, Some(operation))? {
            return Ok(claim);
        }

        due += 1;
    }

    Err(OpError::Persistence(
        "no free second for a manual run".to_owned(),
    ))
}

fn replayed(task: TaskRow, run: RunRow) -> Claim {
    Claim {
        task,
        run,
        send: false,
        replayed: true,
        notice: None,
    }
}
