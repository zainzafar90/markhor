use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use crate::find::hidden_store::fill_chat_marks;
use crate::history::block_write::{BlockRow, insert_block};
use crate::journal::append::{to_i64, to_u64};
use crate::op_error::OpError;
use crate::rewind::hide::KEEPS_QUEUED;

/* blocks a fork copies per statement */
pub const COPY_CAP: u64 = 10_000;

/* tool output, approvals, questions stay with source */
pub fn shown_blocks() -> String {
    format!(
        "conversation_id = ?1 AND ordinal <= ?2 AND rewind_id IS NULL
    AND kind IN ('user_text', 'assistant_text', 'reasoning', 'tool', 'notice', 'run_status')
    AND {KEEPS_QUEUED}"
    )
}

const COPY_COLUMNS: &str = "kind, text, tool_id, name, input_preview, is_error, output_preview,
    run_status, error, end_reason";

pub struct Copied {
    pub copied: u64,
    pub truncated: bool,
}

/* read-only blocks: no command, run, blob links */
pub fn copy_blocks(
    conn: &Connection,
    source: ConversationId,
    new_chat: ConversationId,
    up_to: u64,
    source_title: &str,
) -> Result<Copied, OpError> {
    copy_capped(conn, (source, new_chat), up_to, source_title, COPY_CAP)
}

pub fn copy_capped(
    conn: &Connection,
    (source, new_chat): (ConversationId, ConversationId),
    up_to: u64,
    source_title: &str,
    cap: u64,
) -> Result<Copied, OpError> {
    let (src, up_to_i) = (source.to_string(), to_i64(up_to)?);
    let shown = shown_blocks();

    let total: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM blocks WHERE {shown}"),
        params![src, up_to_i],
        |row| row.get(0),
    )?;

    let truncated = to_u64(total)? > cap;

    let picked = match truncated {
        true => format!(
            "ordinal IN (SELECT ordinal FROM blocks WHERE {shown} ORDER BY ordinal DESC LIMIT {})
             OR ordinal = (SELECT MIN(ordinal) FROM blocks WHERE {shown} AND kind = 'user_text')",
            cap.saturating_sub(1)
        ),
        false => "1".to_owned(),
    };

    let new_id = new_chat.to_string();

    let copied = conn.execute(
        &format!(
            "INSERT INTO blocks (conversation_id, ordinal, block_id, {COPY_COLUMNS})
             SELECT ?3, ROW_NUMBER() OVER (ORDER BY ordinal), 'fk:' || ?3 || ':' || ordinal,
                    {COPY_COLUMNS}
             FROM blocks WHERE {shown} AND ({picked}) ORDER BY ordinal"
        ),
        params![src, up_to_i, new_id],
    )?;

    conn.execute(
        "UPDATE conversations SET next_ordinal = ?2 WHERE conversation_id = ?1",
        params![new_id, copied as i64 + 1],
    )?;

    fill_chat_marks(conn, &new_id)?;

    insert_block(
        conn,
        new_chat,
        BlockRow {
            block_id: format!("seam:{new_chat}"),
            kind: "fork_seam",
            text: Some(source.to_string()),
            name: Some(source_title.to_owned()),
            ..BlockRow::default()
        },
    )?;

    Ok(Copied {
        copied: copied as u64,
        truncated,
    })
}

#[cfg(test)]
#[path = "rewind-fork-copy-tests.rs"]
mod tests;
