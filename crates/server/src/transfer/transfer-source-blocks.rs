use markhor_contract::attachment::AttachmentRef;
use markhor_contract::ids::ConversationId;
use markhor_contract::transfer_manifest::{BlocksPage, MovedBlock};
use markhor_contract::transfer_steps::{BLOCK_PAGE, BLOCK_PAGE_BYTES, MAX_MOVED_BLOCKS};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::history::block_user::stored_attachments;
use crate::journal::append::{to_i64, to_u64};
use crate::op_error::OpError;
use crate::rewind::fork_copy::shown_blocks;

/* the blocks that move: fork's shown set, newest kept past the cap, plus the first message */
pub struct Window {
    chat: String,
    from: i64,
    first_user: Option<i64>,
    pub total: u64,
}

pub fn window(conn: &Connection, chat: ConversationId) -> Result<Window, OpError> {
    let shown = shown_blocks();
    let chat = chat.to_string();

    let counted: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM blocks WHERE {shown}"),
        params![chat, i64::MAX],
        |row| row.get(0),
    )?;

    let first_user: Option<i64> = conn.query_row(
        &format!("SELECT MIN(ordinal) FROM blocks WHERE {shown} AND kind = 'user_text'"),
        params![chat, i64::MAX],
        |row| row.get(0),
    )?;

    let from = match to_u64(counted)? > MAX_MOVED_BLOCKS {
        true => conn
            .query_row(
                &format!(
                    "SELECT ordinal FROM blocks WHERE {shown} ORDER BY ordinal DESC LIMIT 1 OFFSET ?3"
                ),
                params![chat, i64::MAX, to_i64(MAX_MOVED_BLOCKS - 2)?],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or(0),
        false => 0,
    };

    Ok(Window {
        chat,
        from,
        first_user,
        total: kept_blocks(to_u64(counted)?, from, first_user),
    })
}

/* the rows `read_page` serves: past the cap, the newest plus the first message */
fn kept_blocks(counted: u64, from: i64, first_user: Option<i64>) -> u64 {
    if counted <= MAX_MOVED_BLOCKS {
        return counted;
    }

    let first_outside = first_user.is_some_and(|ordinal| ordinal < from);

    MAX_MOVED_BLOCKS - 1 + u64::from(first_outside)
}

const COLUMNS: &str = "ordinal, block_id, kind, text, tool_id, name, input_preview, is_error,
    output_preview, run_status, error, end_reason, attachments";

fn moved(row: &Row<'_>) -> rusqlite::Result<(i64, MovedBlock, Option<String>)> {
    Ok((
        row.get(0)?,
        MovedBlock {
            source_block_id: row.get(1)?,
            kind: row.get(2)?,
            text: row.get(3)?,
            tool_id: row.get(4)?,
            name: row.get(5)?,
            input_preview: row.get(6)?,
            is_error: row.get(7)?,
            output_preview: row.get(8)?,
            run_status: row.get(9)?,
            error: row.get(10)?,
            end_reason: row.get(11)?,
            attachments: None,
        },
        row.get(12)?,
    ))
}

fn weight(block: &MovedBlock) -> usize {
    [&block.text, &block.input_preview, &block.output_preview]
        .into_iter()
        .map(|part| part.as_ref().map_or(0, String::len))
        .sum()
}

/* `after` is the last ordinal the hub holds; zero starts */
pub fn read_page(conn: &Connection, window: &Window, after: u64) -> Result<BlocksPage, OpError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM blocks WHERE {} AND (ordinal >= ?3 OR ordinal = ?4) AND ordinal > ?5
         ORDER BY ordinal LIMIT ?6",
        shown_blocks()
    );

    let mut statement = conn.prepare_cached(&sql)?;

    let rows = statement.query_map(
        params![
            window.chat,
            i64::MAX,
            window.from,
            window.first_user,
            to_i64(after)?,
            to_i64(BLOCK_PAGE)?
        ],
        moved,
    )?;

    let mut blocks = Vec::new();
    let mut last = None;
    let mut bytes = 0;
    let mut stopped = false;

    for row in rows {
        let (ordinal, mut block, attachments) = row?;
        let refs: Vec<AttachmentRef> = stored_attachments(attachments)?;

        block.attachments = (!refs.is_empty()).then_some(refs);
        bytes += weight(&block);
        last = Some(to_u64(ordinal)?);
        blocks.push(block);

        if bytes >= BLOCK_PAGE_BYTES {
            stopped = true;

            break;
        }
    }

    let full = blocks.len() as u64 >= BLOCK_PAGE || stopped;

    Ok(BlocksPage {
        next_after: last.filter(|_| full),
        blocks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_count_is_what_the_pages_serve_past_the_cap() {
        assert_eq!(kept_blocks(500, 0, Some(3)), 500);
        assert_eq!(kept_blocks(20_000, 11_000, Some(3)), MAX_MOVED_BLOCKS);

        assert_eq!(
            kept_blocks(20_000, 11_000, Some(12_000)),
            MAX_MOVED_BLOCKS - 1
        );

        assert_eq!(kept_blocks(20_000, 11_000, None), MAX_MOVED_BLOCKS - 1);
    }
}
