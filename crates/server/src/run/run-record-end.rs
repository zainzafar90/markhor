use markhor_contract::block::run_status_block_id;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::{Event, RunEndStatus};
use markhor_contract::ids::{AccountId, RunId};
use markhor_contract::run_end::EndReason;
use rusqlite::{Connection, params};

use crate::account::store::stored_account;
use crate::approval::expire::expire_run_approvals;
use crate::command::status::set_status;
use crate::handoff::start::project_run_settled;
use crate::history::block_write::{BlockRow, insert_block};
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::process::record::clear_process;
use crate::process::spawn_attempt::clear_spawn_attempt;
use crate::question::expire::expire_run_questions;
use crate::queue::pause_owner::set_last_run_end;
use crate::queue::state::pause_queue;
use crate::run::end_status::end_status_text;
use crate::run::record::{RunOutcome, RunScope};
use crate::run::steer::settle_missed_steers;

/* dispatch step 4: end, then pause unless completed */
pub fn record_end(conn: &Connection, scope: &RunScope, outcome: RunOutcome) -> Result<(), OpError> {
    clear_process(conn, scope.run_id)?;
    clear_spawn_attempt(conn, scope.run_id)?;

    record_end_keeping_process(conn, scope, outcome)
}

/* boot only: unconfirmed-gone agent group stays owned */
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
            let ended = scope.journal_envelope(
                conn,
                &at,
                Event::RunEnded {
                    status,
                    error,
                    reason,
                    account: run_account(conn, scope.run_id)?,
                },
            )?;

            set_last_run_end(conn, scope.conversation_id, ended.seq)?;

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

    project_run_settled(conn, scope.conversation_id, scope.run_id, scope.command_id)
}

/* dispatch row never changes */
fn run_account(conn: &Connection, run: RunId) -> Result<Option<AccountId>, OpError> {
    let stored: Option<String> = conn.query_row(
        "SELECT account_id FROM run_dispatches WHERE run_id = ?1",
        params![run.to_string()],
        |row| row.get(0),
    )?;

    stored_account(stored)
}
