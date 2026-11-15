use markhor_contract::conversation_marks::{ConversationMarks, Snooze};
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, Row, params};

use crate::journal::append::{to_i64, to_u64};
use crate::op_error::OpError;

pub const MARK_COLUMNS: &str =
    "c.seen_seq, c.pinned, c.snooze_after_seq, c.snooze_until, c.auto_resume, c.sort_order,
     c.keep_on_deck";

pub type MarkColumns = (
    i64,
    bool,
    Option<i64>,
    Option<String>,
    bool,
    Option<i64>,
    bool,
);

pub fn read_mark_columns(row: &Row, start: usize) -> rusqlite::Result<MarkColumns> {
    Ok((
        row.get(start)?,
        row.get(start + 1)?,
        row.get(start + 2)?,
        row.get(start + 3)?,
        row.get(start + 4)?,
        row.get(start + 5)?,
        row.get(start + 6)?,
    ))
}

pub fn marks_from_columns(columns: MarkColumns) -> Result<ConversationMarks, OpError> {
    let (seen_seq, pinned, after_seq, until, auto_resume, order, keep_on_deck) = columns;

    let snooze = match (after_seq, until) {
        (Some(after_seq), until) => Some(Snooze {
            after_seq: to_u64(after_seq)?,
            until,
        }),
        (None, None) => None,
        (None, Some(_)) => {
            return Err(OpError::Persistence(
                "snooze_until stored without snooze_after_seq".to_owned(),
            ));
        }
    };

    Ok(ConversationMarks {
        seen_seq: to_u64(seen_seq)?,
        pinned,
        snooze,
        auto_resume,
        keep_on_deck,
        order: order.map(to_u64).transpose()?,
    })
}

/* the write path and journal replay share this */
pub fn save_marks(
    conn: &Connection,
    id: ConversationId,
    marks: &ConversationMarks,
) -> Result<(), OpError> {
    let after_seq = marks
        .snooze
        .as_ref()
        .map(|snooze| to_i64(snooze.after_seq))
        .transpose()?;

    let until = marks
        .snooze
        .as_ref()
        .and_then(|snooze| snooze.until.clone());

    let changed = conn.execute(
        "UPDATE conversations SET seen_seq = ?2, pinned = ?3, snooze_after_seq = ?4,
            snooze_until = ?5, auto_resume = ?6, sort_order = ?7, keep_on_deck = ?8
         WHERE conversation_id = ?1",
        params![
            id.to_string(),
            to_i64(marks.seen_seq)?,
            marks.pinned,
            after_seq,
            until,
            marks.auto_resume,
            marks.order.map(to_i64).transpose()?,
            marks.keep_on_deck
        ],
    )?;

    if changed != 1 {
        return Err(OpError::not_found("conversation not found"));
    }

    Ok(())
}
