use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::find::hidden_store::store_marks;
use crate::history::block_write::{BlockRow, insert_block};
use crate::op_error::OpError;

/* reply text comes back so marks follow it */
const APPEND_SQL: &str = "UPDATE blocks SET text = text || ?2 WHERE block_id = ?1
    RETURNING rowid, CASE kind WHEN 'assistant_text' THEN text END";

pub fn append_block_text(
    conn: &Connection,
    conversation_id: ConversationId,
    row: BlockRow,
    chunk: &str,
) -> Result<(), OpError> {
    let appended: Option<(i64, Option<String>)> = conn
        .query_row(APPEND_SQL, params![row.block_id, chunk], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .optional()?;

    match appended {
        Some((rowid, Some(text))) => store_marks(conn, rowid, &text),
        Some((_, None)) => Ok(()),
        None => insert_block(
            conn,
            conversation_id,
            BlockRow {
                text: Some(chunk.to_owned()),
                ..row
            },
        ),
    }
}
