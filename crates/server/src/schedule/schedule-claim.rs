use rusqlite::{Connection, params};
use uuid::Uuid;
use zenro_contract::ids::ScheduleTaskId;
use zenro_contract::schedule_plan::ScheduleTarget;
use zenro_contract::schedule_run::ScheduleRunState;

use crate::op_error::OpError;
use crate::schedule::fire_plan::{Plan, plan_fire};
use crate::schedule::guards::{Skip, check_guards};
use crate::schedule::notice::once_a_day;
use crate::schedule::ops::WAITING_FOR_OK;
use crate::schedule::run_row::{RunRow, prune_runs, run_at};
use crate::schedule::task_row::{TaskRow, find_task};

/* a run written down; send is true when a turn must still be queued */
#[derive(Clone)]
pub struct Claim {
    pub task: TaskRow,
    pub run: RunRow,
    pub send: bool,
    pub replayed: bool,
    /* skipped and missed runs tell the person once a day */
    pub notice: Option<String>,
}

enum Verdict {
    Send,
    End(ScheduleRunState, String),
}

fn insert_run(
    conn: &Connection,
    task: &TaskRow,
    due_at: i64,
    now: i64,
    verdict: &Verdict,
) -> Result<bool, OpError> {
    let (state, reason, ended) = match verdict {
        Verdict::Send => (ScheduleRunState::Pending, None, None),
        Verdict::End(state, reason) => (*state, Some(reason.as_str()), Some(now)),
    };
    let chat = match &task.target {
        ScheduleTarget::Chat { conversation_id } => Some(conversation_id.to_string()),
        ScheduleTarget::NewChat { .. } => None,
    };
    let inserted = conn.execute(
        "INSERT INTO schedule_runs (run_id, task_id, due_at, state, reason, conversation_id,
             created_at, ended_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT (task_id, due_at) DO NOTHING",
        params![
            Uuid::now_v7().to_string(),
            task.task_id.to_string(),
            due_at,
            state.as_str(),
            reason,
            chat,
            now,
            ended
        ],
    )?;

    Ok(inserted == 1)
}

/* None: someone else already took this due time */
fn finish_claim(
    conn: &Connection,
    task: &TaskRow,
    due_at: i64,
    now: i64,
    verdict: Verdict,
    notify: bool,
) -> Result<Option<Claim>, OpError> {
    if !insert_run(conn, task, due_at, now, &verdict)? {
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

    prune_runs(conn, task.task_id)?;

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

fn verdict_for(conn: &Connection, task: &TaskRow, now: i64) -> Result<Verdict, OpError> {
    let Some(skip) = check_guards(conn, task, now)? else {
        return Ok(Verdict::Send);
    };

    if skip.pauses_task() {
        stop_task(conn, task.task_id, skip)?;
    }

    Ok(Verdict::End(
        ScheduleRunState::Skipped,
        skip.reason().to_owned(),
    ))
}

fn stop_task(conn: &Connection, task_id: ScheduleTaskId, skip: Skip) -> Result<(), OpError> {
    conn.execute(
        "UPDATE schedule_tasks SET enabled = 0, next_due_at = NULL, paused_reason = ?2
         WHERE task_id = ?1",
        params![task_id.to_string(), skip.reason()],
    )?;

    Ok(())
}

/* the timer's claim: the task moves on, then the run is written */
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

    finish_claim(conn, &task, due, now, verdict, true)
}

/* run now: the schedule is untouched; a repeat in one second replays */
pub fn claim_manual(
    conn: &Connection,
    task_id: ScheduleTaskId,
    now: i64,
) -> Result<Claim, OpError> {
    let task = find_task(conn, task_id)?.ok_or_else(|| OpError::not_found("task not found"))?;

    if task.paused_reason.as_deref() == Some(WAITING_FOR_OK) {
        return Err(OpError::invalid("enable this task before running it"));
    }

    let verdict = verdict_for(conn, &task, now)?;

    if let Some(claim) = finish_claim(conn, &task, now, now, verdict, false)? {
        return Ok(claim);
    }

    let run = run_at(conn, task_id, now)?
        .ok_or_else(|| OpError::Persistence("replayed run vanished".to_owned()))?;

    Ok(Claim {
        task,
        run,
        send: false,
        replayed: true,
        notice: None,
    })
}
