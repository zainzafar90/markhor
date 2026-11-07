use markhor_contract::adapter::{ApprovalAnswer, ApprovalDecision, QuestionAnswer};
use markhor_contract::event::ApprovalStatus;
use markhor_contract::ids::RunId;
use markhor_contract::question::QuestionStatus;
use rusqlite::{Connection, params};

use crate::approval::row::{self as approval_row, journal_resolved};
use crate::op_error::OpError;
use crate::question::row::{self as question_row, journal_answered};
use crate::store::open::EnvironmentMeta;

/* the agent hears these before the steer */
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Declined {
    pub decisions: Vec<ApprovalDecision>,
    pub answers: Vec<QuestionAnswer>,
}

/* B10: a steer declines what the run asks */
pub fn decline_pending(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    run_id: RunId,
) -> Result<Declined, OpError> {
    Ok(Declined {
        decisions: deny_approvals(conn, meta, at, run_id)?,
        answers: skip_questions(conn, meta, at, run_id)?,
    })
}

fn deny_approvals(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    run_id: RunId,
) -> Result<Vec<ApprovalDecision>, OpError> {
    let mut statement = conn.prepare(&format!(
        "UPDATE approvals SET status = 'denied', resolved_at = ?2
         WHERE run_id = ?1 AND status = 'pending' RETURNING {}",
        approval_row::SCOPE_COLUMNS
    ))?;
    let raw = statement
        .query_map(params![run_id.to_string(), at], approval_row::read_scope)?
        .collect::<Result<Vec<_>, _>>()?;
    let mut scopes = raw
        .into_iter()
        .map(approval_row::into_scope)
        .collect::<Result<Vec<_>, _>>()?;

    scopes.sort_by_key(|scope| scope.approval_id);

    for scope in &scopes {
        journal_resolved(conn, meta, at, scope, ApprovalStatus::Denied)?;
    }

    Ok(scopes
        .into_iter()
        .map(|scope| ApprovalDecision {
            native_id: scope.native_id,
            answer: ApprovalAnswer::Deny,
        })
        .collect())
}

fn skip_questions(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    run_id: RunId,
) -> Result<Vec<QuestionAnswer>, OpError> {
    let mut statement = conn.prepare(&format!(
        "UPDATE questions SET status = 'skipped', answers = '[]', answered_at = ?2
         WHERE run_id = ?1 AND status = 'pending' RETURNING {}",
        question_row::SCOPE_COLUMNS
    ))?;
    let raw = statement
        .query_map(params![run_id.to_string(), at], question_row::read_scope)?
        .collect::<Result<Vec<_>, _>>()?;
    let mut scopes = raw
        .into_iter()
        .map(question_row::into_scope)
        .collect::<Result<Vec<_>, _>>()?;

    scopes.sort_by_key(|scope| scope.question_id);

    for scope in &scopes {
        journal_answered(conn, meta, at, scope, QuestionStatus::Skipped)?;
    }

    Ok(scopes
        .into_iter()
        .map(|scope| QuestionAnswer {
            native_id: scope.native_id,
            answers: Vec::new(),
            skipped: true,
        })
        .collect())
}
