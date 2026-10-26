use rusqlite::{Connection, params};
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::{CommandId, ScheduleRunId};
use zenro_contract::schedule_run::ScheduleRunState;

use crate::command::status::parse_status;
use crate::op_error::OpError;

const NOW_SECONDS: &str = "CAST(strftime('%s', 'now') AS INTEGER)";

/* a run is done or failed only when its turn ends */
pub fn run_state_of(status: CommandStatus) -> Option<(ScheduleRunState, Option<&'static str>)> {
    match status {
        CommandStatus::Queued | CommandStatus::Dispatching => {
            Some((ScheduleRunState::Queued, None))
        }
        CommandStatus::Running => Some((ScheduleRunState::Running, None)),
        CommandStatus::Completed | CommandStatus::Delivered => Some((ScheduleRunState::Done, None)),
        CommandStatus::Failed => Some((ScheduleRunState::Failed, Some("turn failed"))),
        CommandStatus::Interrupted => Some((ScheduleRunState::Failed, Some("interrupted"))),
        CommandStatus::DispatchUnknown => {
            Some((ScheduleRunState::Failed, Some("delivery unknown")))
        }
        CommandStatus::Cancelled => Some((ScheduleRunState::Skipped, Some("cancelled"))),
        CommandStatus::Steering => None,
    }
}

/* runs in the same transaction as the status change */
pub fn on_command_status(
    conn: &Connection,
    command_id: CommandId,
    status: CommandStatus,
) -> Result<(), OpError> {
    let Some((state, reason)) = run_state_of(status) else {
        return Ok(());
    };
    let sql = format!(
        "UPDATE schedule_runs SET state = ?2, reason = ?3,
             ended_at = CASE WHEN ?4 THEN {NOW_SECONDS} END
         WHERE command_id = ?1 AND (state <> ?2 OR reason IS NOT ?3)"
    );

    conn.execute(
        &sql,
        params![
            command_id.to_string(),
            state.as_str(),
            reason,
            !state.is_open()
        ],
    )?;

    Ok(())
}

/* a run whose turn ended while the server was down */
pub fn sync_open_runs(conn: &Connection) -> Result<usize, OpError> {
    let mut statement = conn.prepare(
        "SELECT r.command_id, s.status FROM schedule_runs r
         JOIN command_states s ON s.command_id = r.command_id
         WHERE r.state IN ('queued', 'running')",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut settled = 0;

    for row in rows {
        let (command_id, status) = row?;
        let command_id = CommandId(crate::command::receipt::parse_uuid(&command_id)?);

        on_command_status(conn, command_id, parse_status(&status)?)?;
        settled += 1;
    }

    Ok(settled)
}

/* nothing is sending at boot, so every pending run is stale */
pub fn fail_pending(conn: &Connection, reason: &str) -> Result<usize, OpError> {
    let sql = format!(
        "UPDATE schedule_runs SET state = 'failed', reason = ?1, ended_at = {NOW_SECONDS}
         WHERE state = 'pending'"
    );

    Ok(conn.execute(&sql, [reason])?)
}

/* only a pending run can fail to send */
pub fn fail_run(conn: &Connection, run_id: ScheduleRunId, reason: &str) -> Result<bool, OpError> {
    let sql = format!(
        "UPDATE schedule_runs SET state = 'failed', reason = ?2, ended_at = {NOW_SECONDS}
         WHERE run_id = ?1 AND state = 'pending'"
    );

    Ok(conn.execute(&sql, params![run_id.to_string(), reason])? == 1)
}

pub fn mark_queued(
    conn: &Connection,
    run_id: ScheduleRunId,
    command_id: CommandId,
    conversation_id: zenro_contract::ids::ConversationId,
) -> Result<(), OpError> {
    let changed = conn.execute(
        "UPDATE schedule_runs SET state = 'queued', command_id = ?2, conversation_id = ?3
         WHERE run_id = ?1 AND state = 'pending'",
        params![
            run_id.to_string(),
            command_id.to_string(),
            conversation_id.to_string()
        ],
    )?;

    if changed != 1 {
        return Err(OpError::Persistence(format!(
            "scheduled run {run_id} was not pending when queued"
        )));
    }

    Ok(())
}
