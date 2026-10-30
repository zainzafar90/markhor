use std::collections::HashMap;

use markhor_contract::block::AttentionKind;
use markhor_contract::conversation_outcome::{LastRunOutcome, PendingAsk};
use markhor_contract::event::RunEndStatus;
use markhor_contract::ids::{ApprovalId, QuestionId};
use rusqlite::Connection;

use crate::command::receipt::parse_uuid;
use crate::conversation::ask_summary::{QUESTION_LABEL, approval_label};
use crate::conversation::reason_label::reason_label;
use crate::op_error::OpError;

/* rewound ends never count; cross join keeps chats outer */
const OUTCOMES_SQL: &str = "SELECT c.conversation_id, e.run_status, e.error, e.end_reason
    FROM conversations c CROSS JOIN blocks e ON e.conversation_id = c.conversation_id
        AND e.ordinal = (SELECT MAX(b.ordinal) FROM blocks b
            WHERE b.conversation_id = c.conversation_id AND b.kind = 'run_status'
                AND b.rewind_id IS NULL)
    WHERE (c.archived_at IS NOT NULL) = ?1";

/* the item's block ordinal orders items; timestamps can tie */
const PENDING_SQL: &str = "SELECT a.conversation_id, 0, a.approval_id, a.tool_name, b.ordinal
        FROM approvals a JOIN blocks b ON b.block_id = 'apr:' || a.approval_id
        WHERE a.status = 'pending'
    UNION ALL
    SELECT q.conversation_id, 1, q.question_id, '', b.ordinal
        FROM questions q JOIN blocks b ON b.block_id = 'qst:' || q.question_id
        WHERE q.status = 'pending'";

fn stored_status(text: &str) -> Result<RunEndStatus, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("unknown stored run value {text}")))
}

fn outcome_of(
    status: &str,
    error: Option<&str>,
    end_reason: Option<&str>,
) -> Result<LastRunOutcome, OpError> {
    let status = stored_status(status)?;
    let reason = reason_label(status, error, end_reason).map(str::to_owned);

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

        found.insert(
            id,
            outcome_of(&status, error.as_deref(), end_reason.as_deref())?,
        );
    }

    Ok(found)
}

struct PendingRow {
    chat: String,
    ordinal: i64,
    ask: PendingAsk,
}

fn pending_row(row: &rusqlite::Row<'_>) -> Result<PendingRow, OpError> {
    let kind: i64 = row.get(1)?;
    let id: String = row.get(2)?;
    let tool_name: String = row.get(3)?;
    let ask = if kind == 0 {
        PendingAsk::Approval {
            approval_id: ApprovalId(parse_uuid(&id)?),
            summary: approval_label(&tool_name).to_owned(),
        }
    } else {
        PendingAsk::Question {
            question_id: QuestionId(parse_uuid(&id)?),
            summary: QUESTION_LABEL.to_owned(),
        }
    };

    Ok(PendingRow {
        chat: row.get(0)?,
        ordinal: row.get(4)?,
        ask,
    })
}

/* highest block ordinal per chat; ordinals never tie within a chat */
fn newest_per_chat(rows: Vec<PendingRow>) -> HashMap<String, PendingAsk> {
    let mut newest: HashMap<String, (i64, PendingAsk)> = HashMap::new();

    for row in rows {
        let wins = newest
            .get(&row.chat)
            .is_none_or(|(held, _)| row.ordinal > *held);

        if wins {
            newest.insert(row.chat, (row.ordinal, row.ask));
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

#[cfg(test)]
#[path = "conversation-summary-plan-tests.rs"]
mod plan_tests;
