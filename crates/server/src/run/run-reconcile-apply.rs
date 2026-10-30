use markhor_contract::block::recovered_text_block_id;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::{Event, RunEndStatus};
use markhor_contract::reconcile::{Reconciled, RecoveryNote};
use rusqlite::Connection;

use crate::command::status::command_status;
use crate::history::block_write::set_recovery;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::run::record::{DeltaKind, RunOutcome, RunScope, record_delta, record_end};
use crate::transfer::moves::refuse_if_leaving;

pub const NOT_STARTED_ERROR: &str = "never reached the agent (checked its history)";

/* false: the user settled it first */
pub fn apply_reconciled(
    conn: &Connection,
    scope: &RunScope,
    answer: Reconciled,
) -> Result<bool, OpError> {
    if command_status(conn, scope.command_id)? != CommandStatus::DispatchUnknown {
        return Ok(false);
    }

    /* the answer would add output to a chat that is leaving */
    refuse_if_leaving(conn, scope.conversation_id)?;

    let at = now(conn)?;
    let outcome = answer.outcome();
    let (evidence, text, end) = match answer {
        Reconciled::NotStarted { evidence } => (
            evidence,
            None,
            Some(ended(RunEndStatus::Failed, Some(NOT_STARTED_ERROR))),
        ),
        Reconciled::Completed { evidence, text } => {
            (evidence, text, Some(ended(RunEndStatus::Completed, None)))
        }
        Reconciled::Interrupted { evidence, text } => {
            (evidence, text, Some(ended(RunEndStatus::Interrupted, None)))
        }
        Reconciled::Unknown { reason } => (reason, None, None),
    };

    scope.journal(
        conn,
        &at,
        Event::RunReconciled {
            outcome,
            evidence: evidence.clone(),
        },
    )?;
    set_recovery(conn, scope.command_id, &RecoveryNote { outcome, evidence })?;

    if let Some(text) = text.filter(|text| !text.is_empty()) {
        let block_id = recovered_text_block_id(scope.run_id);

        record_delta(conn, scope, DeltaKind::Text, block_id, text)?;
    }

    if let Some(end) = end {
        record_end(conn, scope, end)?;
    }

    Ok(true)
}

fn ended(status: RunEndStatus, error: Option<&str>) -> RunOutcome {
    RunOutcome::Ended {
        status,
        error: error.map(str::to_owned),
        reason: None,
    }
}
