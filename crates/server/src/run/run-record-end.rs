use markhor_contract::block::run_status_block_id;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::{Event, RunEndStatus};
use markhor_contract::run_end::EndReason;
use rusqlite::Connection;

use crate::approval::expire::expire_run_approvals;
use crate::command::status::set_status;
use crate::handoff::start::{on_run_settled, run_delivered};
use crate::history::block_write::{BlockRow, insert_block};
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::process::record::clear_process;
use crate::question::expire::expire_run_questions;
use crate::queue::state::pause_queue;
use crate::run::end_status::end_status_text;
use crate::run::record::{RunOutcome, RunScope};
use crate::run::steer::settle_missed_steers;

/* dispatch step 4: end, then pause unless completed */
pub fn record_end(conn: &Connection, scope: &RunScope, outcome: RunOutcome) -> Result<(), OpError> {
    clear_process(conn, scope.run_id)?;

    record_end_keeping_process(conn, scope, outcome)
}

/* boot only: an agent group not confirmed gone stays owned */
pub fn record_end_keeping_process(
    conn: &Connection,
    scope: &RunScope,
    outcome: RunOutcome,
) -> Result<(), OpError> {
    let at = now(conn)?;

    expire_run_approvals(conn, scope.meta, scope.run_id)?;
    expire_run_questions(conn, scope.meta, scope.run_id)?;
    settle_missed_steers(conn, scope, &at, &outcome)?;

    match outcome {
        RunOutcome::Ended {
            status,
            error,
            reason,
        } => {
            let (command_status, pause_reason) = match status {
                RunEndStatus::Completed => (CommandStatus::Completed, None),
                RunEndStatus::Failed => (CommandStatus::Failed, Some("run failed")),
                RunEndStatus::Interrupted => (CommandStatus::Interrupted, Some("run interrupted")),
            };
            let row = BlockRow {
                run_status: Some(end_status_text(status)),
                error: error.clone(),
                end_reason: reason.map(EndReason::as_str),
                ..scope.block(run_status_block_id(scope.run_id).0, "run_status")
            };

            set_status(conn, scope.command_id, command_status)?;
            insert_block(conn, scope.conversation_id, row)?;
            scope.journal(
                conn,
                &at,
                Event::RunEnded {
                    status,
                    error,
                    reason,
                },
            )?;

            if let Some(reason) = pause_reason {
                pause_queue(conn, scope.meta, &at, scope.conversation_id, reason)?;
            }
        }
        RunOutcome::Unknown { reason } => {
            set_status(conn, scope.command_id, CommandStatus::DispatchUnknown)?;
            scope.journal(conn, &at, Event::RunDispatchUnknown { reason })?;
            pause_queue(
                conn,
                scope.meta,
                &at,
                scope.conversation_id,
                "dispatch unknown",
            )?;
        }
    }

    let delivered = run_delivered(conn, scope.conversation_id, scope.run_id, scope.command_id)?;

    on_run_settled(conn, scope.conversation_id, scope.run_id, delivered)
}
