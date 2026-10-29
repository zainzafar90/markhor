use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::block::AttentionKind;
use zenro_contract::conversation_outcome::{LastRunOutcome, PendingAsk, REASON_MAX_CHARS};
use zenro_contract::event::RunEndStatus;
use zenro_contract::ids::{ApprovalId, QuestionId};
use zenro_contract::question::AgentQuestion;

use crate::command::receipt::parse_uuid;
use crate::git::redact::redact;
use crate::op_error::OpError;

const NO_QUESTION_TEXT: &str = "Has a question";

/* the stored text is the failure; the end reason is the fallback */
fn short_reason(error: Option<String>, end_reason: Option<String>) -> Option<String> {
    let text = redact(error.as_deref().unwrap_or_default());
    let text = text.trim();

    if text.is_empty() {
        return end_reason;
    }

    Some(text.chars().take(REASON_MAX_CHARS).collect())
}

/* the newest run_status block, so replay and rebuild agree */
pub fn last_run_outcome(
    conn: &Connection,
    conversation_id: &str,
) -> Result<Option<LastRunOutcome>, OpError> {
    let row = conn
        .prepare_cached(
            "SELECT run_status, error, end_reason FROM blocks
             WHERE conversation_id = ?1 AND kind = 'run_status'
             ORDER BY ordinal DESC LIMIT 1",
        )?
        .query_row([conversation_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })
        .optional()?;
    let Some((status, error, end_reason)) = row else {
        return Ok(None);
    };
    let status: RunEndStatus = serde_json::from_value(serde_json::Value::String(status.clone()))
        .map_err(|_| OpError::Persistence(format!("unknown stored run value {status}")))?;
    let reason = match status {
        RunEndStatus::Completed => None,
        _ => short_reason(error, end_reason),
    };

    Ok(Some(LastRunOutcome { status, reason }))
}

fn question_summary(raw: &str) -> Result<String, OpError> {
    let questions: Vec<AgentQuestion> = serde_json::from_str(raw)?;

    Ok(questions
        .into_iter()
        .next()
        .map_or_else(|| NO_QUESTION_TEXT.to_owned(), |first| first.question))
}

fn newest_pending(
    conn: &Connection,
    sql: &str,
    conversation_id: &str,
) -> Result<Option<(String, String)>, OpError> {
    Ok(conn
        .prepare_cached(sql)?
        .query_row(params![conversation_id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .optional()?)
}

/* none unless attention is an approval or a question */
pub fn pending_ask(
    conn: &Connection,
    conversation_id: &str,
    attention: Option<AttentionKind>,
) -> Result<Option<PendingAsk>, OpError> {
    match attention {
        Some(AttentionKind::Approval) => newest_pending(
            conn,
            "SELECT approval_id, summary FROM approvals
             WHERE conversation_id = ?1 AND status = 'pending'
             ORDER BY requested_at DESC, rowid DESC LIMIT 1",
            conversation_id,
        )?
        .map(|(id, summary)| {
            Ok::<_, OpError>(PendingAsk::Approval {
                approval_id: ApprovalId(parse_uuid(&id)?),
                summary,
            })
        })
        .transpose(),
        Some(AttentionKind::Question) => newest_pending(
            conn,
            "SELECT question_id, questions FROM questions
             WHERE conversation_id = ?1 AND status = 'pending'
             ORDER BY asked_at DESC, rowid DESC LIMIT 1",
            conversation_id,
        )?
        .map(|(id, raw)| {
            Ok::<_, OpError>(PendingAsk::Question {
                question_id: QuestionId(parse_uuid(&id)?),
                summary: question_summary(&raw)?,
            })
        })
        .transpose(),
        _ => Ok(None),
    }
}

#[cfg(test)]
#[path = "conversation-summary-facts-tests.rs"]
mod tests;
