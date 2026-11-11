use markhor_contract::conversation_marks::{ConversationMarks, MarkChange, MarksReply};
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::conversation::marks_row::{
    MARK_COLUMNS, marks_from_columns, read_mark_columns, save_marks,
};
use crate::conversation::marks_rule::{MarkFacts, next_marks};
use crate::conversation::order::move_in;
use crate::journal::append::{append_quiet, now, to_u64};
use crate::journal::read::journal_head;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;
use crate::store::schema_marks::OUTPUT_SEQ;
use crate::transfer::moves::refuse_if_leaving;

pub async fn mark_conversation(
    store: &Store,
    conversation_id: ConversationId,
    change: MarkChange,
) -> Result<MarksReply, OpError> {
    let meta = store.meta();

    store
        .write(move |tx| mark_in(tx, meta, conversation_id, change))
        .await
}

/* the same marks again journal nothing */
pub fn mark_in(
    tx: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    change: MarkChange,
) -> Result<MarksReply, OpError> {
    if let MarkChange::Move { target, place, run } = change {
        return move_in(tx, meta, conversation_id, target, place, &run);
    }

    /* only pins and snoozes travel */
    if !matches!(change, MarkChange::Seen { .. }) {
        refuse_if_leaving(tx, conversation_id)?;
    }

    let at = now(tx)?;
    let (current, output_seq) = read_marks(tx, conversation_id)?;
    let facts = MarkFacts {
        head: journal_head(tx)?,
        output_seq,
        now: &at,
    };
    let marks = next_marks(&current, normalized(tx, change)?, &facts)?;
    let replayed = marks == current;

    if !replayed {
        save_marks(tx, conversation_id, &marks)?;
        append_quiet(
            tx,
            meta,
            &at,
            conversation_id,
            Event::ConversationMarked(marks.clone()),
        )?;
    }

    Ok(MarksReply {
        environment_id: meta.environment_id,
        replayed,
        conversation_id,
        marks,
    })
}

pub fn read_marks(
    conn: &Connection,
    id: ConversationId,
) -> Result<(ConversationMarks, u64), OpError> {
    let row = conn
        .query_row(
            &format!(
                "SELECT {MARK_COLUMNS}, {OUTPUT_SEQ} FROM conversations c
                 WHERE c.conversation_id = ?1"
            ),
            params![id.to_string()],
            |row| Ok((read_mark_columns(row, 0)?, row.get::<_, i64>(6)?)),
        )
        .optional()?;
    let Some((columns, output_seq)) = row else {
        return Err(OpError::not_found("conversation not found"));
    };

    Ok((marks_from_columns(columns)?, to_u64(output_seq)?))
}

/* journal time format, so times compare as text */
fn normalized(conn: &Connection, change: MarkChange) -> Result<MarkChange, OpError> {
    let MarkChange::Snooze { until: Some(until) } = change else {
        return Ok(change);
    };
    let dated = until.len() >= 10 && until.as_bytes().get(4) == Some(&b'-');
    let parsed: Option<String> = if dated {
        conn.query_row(
            "SELECT strftime('%Y-%m-%dT%H:%M:%fZ', ?1)",
            params![until],
            |row| row.get(0),
        )?
    } else {
        None
    };
    let until = parsed.ok_or_else(|| OpError::invalid("snooze until must be an ISO 8601 time"))?;

    Ok(MarkChange::Snooze { until: Some(until) })
}
