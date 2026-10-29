use std::collections::HashMap;

use rusqlite::Connection;
use zenro_contract::block::AttentionKind;
use zenro_contract::conversation_outcome::{LastRunOutcome, PendingAsk};
use zenro_contract::event::RunEndStatus;
use zenro_contract::ids::{ApprovalId, QuestionId};
use zenro_contract::question::AgentQuestion;

use crate::command::receipt::parse_uuid;
use crate::conversation::ask_summary::safe_approval_summary;
use crate::conversation::reason_redact::{short_reason, short_text};
use crate::op_error::OpError;

const NO_QUESTION_TEXT: &str = "Has a question";
const QUESTION_MAX: usize = 200;

/* rewound ends never count */
const OUTCOMES_SQL: &str = "SELECT c.conversation_id, e.run_status, e.error, e.end_reason
    FROM conversations c JOIN blocks e ON e.conversation_id = c.conversation_id
        AND e.ordinal = (SELECT b.ordinal FROM blocks b
            WHERE b.conversation_id = c.conversation_id AND b.kind = 'run_status'
                AND b.rewind_id IS NULL ORDER BY b.ordinal DESC LIMIT 1)
    WHERE (c.archived_at IS NOT NULL) = ?1";

const PENDING_SQL: &str = "SELECT conversation_id, 0, approval_id, tool_name, summary, requested_at
        FROM approvals WHERE status = 'pending'
    UNION ALL
    SELECT conversation_id, 1, question_id, '', questions, asked_at
        FROM questions WHERE status = 'pending'";

fn stored_status(text: &str) -> Result<RunEndStatus, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("unknown stored run value {text}")))
}

fn outcome_of(
    status: &str,
    error: Option<String>,
    end_reason: Option<String>,
) -> Result<LastRunOutcome, OpError> {
    let status = stored_status(status)?;
    let reason = match status {
        RunEndStatus::Completed => None,
        _ => Some(short_reason(error.as_deref().unwrap_or_default()))
            .filter(|text| !text.is_empty())
            .or(end_reason),
    };

    Ok(LastRunOutcome { status, reason })
}

/* chats with no ended run are absent */
pub fn last_outcomes(
    conn: &Connection,
    archived: bool,
) -> Result<HashMap<String, LastRunOutcome>, OpError> {
    let mut statement = conn.prepare_cached(OUTCOMES_SQL)?;
    let rows = statement.query_map([archived], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
            row.get::<_, Option<String>>(3)?,
        ))
    })?;
    let mut found = HashMap::new();

    for row in rows {
        let (id, status, error, end_reason) = row?;

        found.insert(id, outcome_of(&status, error, end_reason)?);
    }

    Ok(found)
}

fn question_summary(raw: &str) -> Result<String, OpError> {
    let questions: Vec<AgentQuestion> = serde_json::from_str(raw)?;
    let text = questions
        .into_iter()
        .next()
        .map_or_else(|| NO_QUESTION_TEXT.to_owned(), |first| first.question);

    Ok(short_text(&text, QUESTION_MAX))
}

struct PendingRow {
    chat: String,
    at: String,
    ask: PendingAsk,
}

fn pending_row(row: &rusqlite::Row<'_>) -> Result<PendingRow, OpError> {
    let kind: i64 = row.get(1)?;
    let id: String = row.get(2)?;
    let tool_name: String = row.get(3)?;
    let text: String = row.get(4)?;
    let ask = if kind == 0 {
        PendingAsk::Approval {
            approval_id: ApprovalId(parse_uuid(&id)?),
            summary: safe_approval_summary(&tool_name, &text),
        }
    } else {
        PendingAsk::Question {
            question_id: QuestionId(parse_uuid(&id)?),
            summary: question_summary(&text)?,
        }
    };

    Ok(PendingRow {
        chat: row.get(0)?,
        at: row.get(5)?,
        ask,
    })
}

/* newest per chat; question wins ties */
fn newest_per_chat(rows: Vec<PendingRow>) -> HashMap<String, PendingAsk> {
    let mut newest: HashMap<String, (String, PendingAsk)> = HashMap::new();

    for row in rows {
        let wins = newest.get(&row.chat).is_none_or(|(at, held)| {
            row.at > *at
                || (row.at == *at
                    && matches!(row.ask, PendingAsk::Question { .. })
                    && matches!(held, PendingAsk::Approval { .. }))
        });

        if wins {
            newest.insert(row.chat, (row.at, row.ask));
        }
    }

    newest
        .into_iter()
        .map(|(chat, (_, ask))| (chat, ask))
        .collect()
}

/* read from partial indexes */
pub fn pending_asks(conn: &Connection) -> Result<HashMap<String, PendingAsk>, OpError> {
    let mut statement = conn.prepare_cached(PENDING_SQL)?;
    let mut rows = statement.query([])?;
    let mut found = Vec::new();

    while let Some(row) = rows.next()? {
        found.push(pending_row(row)?);
    }

    Ok(newest_per_chat(found))
}

/* newest item decides the kind */
pub fn attention_for(
    base: Option<AttentionKind>,
    ask: Option<&PendingAsk>,
) -> Option<AttentionKind> {
    match (base, ask) {
        (
            Some(AttentionKind::Approval | AttentionKind::Question),
            Some(PendingAsk::Approval { .. }),
        ) => Some(AttentionKind::Approval),
        (
            Some(AttentionKind::Approval | AttentionKind::Question),
            Some(PendingAsk::Question { .. }),
        ) => Some(AttentionKind::Question),
        _ => base,
    }
}

#[cfg(test)]
#[path = "conversation-summary-facts-tests.rs"]
mod tests;
