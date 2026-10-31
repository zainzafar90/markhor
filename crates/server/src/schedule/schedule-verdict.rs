use markhor_contract::ids::ScheduleTaskId;
use markhor_contract::schedule_plan::ScheduleTarget;
use markhor_contract::schedule_run::ScheduleRunState;
use rusqlite::{Connection, params};
use uuid::Uuid;

use crate::op_error::OpError;
use crate::schedule::guards::{Skip, check_guards};
use crate::schedule::task_row::TaskRow;

pub enum Verdict {
    Send,
    End(ScheduleRunState, String),
}

pub fn insert_run(
    conn: &Connection,
    task: &TaskRow,
    due_at: i64,
    now: i64,
    verdict: &Verdict,
    operation: Option<Uuid>,
) -> Result<Option<Uuid>, OpError> {
    let (state, reason, ended) = match verdict {
        Verdict::Send => (ScheduleRunState::Pending, None, None),
        Verdict::End(state, reason) => (*state, Some(reason.as_str()), Some(now)),
    };

    let chat = match &task.target {
        ScheduleTarget::Chat { conversation_id } => Some(conversation_id.to_string()),
        ScheduleTarget::NewChat { .. } => None,
    };

    let run_id = Uuid::now_v7();

    let inserted = conn.execute(
        "INSERT INTO schedule_runs (run_id, task_id, due_at, state, reason, conversation_id,
             created_at, ended_at, operation_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT DO NOTHING",
        params![
            run_id.to_string(),
            task.task_id.to_string(),
            due_at,
            state.as_str(),
            reason,
            chat,
            now,
            ended,
            operation.map(|id| id.to_string())
        ],
    )?;

    Ok((inserted == 1).then_some(run_id))
}

pub fn verdict_for(conn: &Connection, task: &TaskRow, now: i64) -> Result<Verdict, OpError> {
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
