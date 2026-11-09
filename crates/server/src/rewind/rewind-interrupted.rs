use markhor_contract::event::Event;
use markhor_contract::ids::{BlockId, ConversationId, Seq};
use markhor_contract::rewind::REWIND_INTERRUPTED_TEXT;
use rusqlite::Connection;

use crate::command::receipt::parse_uuid;
use crate::conversation::create::chat_event;
use crate::history::block_write::{BlockRow, block_exists, insert_block};
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

/* live and rebuild share it; keyed by journal seq */
pub fn store_interrupted(conn: &Connection, chat: ConversationId, seq: Seq) -> Result<(), OpError> {
    let block_id = BlockId(format!("rewind-interrupted:{seq}"));

    if block_exists(conn, &block_id)? {
        return Ok(());
    }

    insert_block(
        conn,
        chat,
        BlockRow {
            block_id: block_id.0,
            kind: "notice",
            text: Some(REWIND_INTERRUPTED_TEXT.to_owned()),
            ..BlockRow::default()
        },
    )
}

/* boot repair of a restore that carried a rewind */
pub fn note_interrupted(
    conn: &Connection,
    meta: EnvironmentMeta,
    restore_id: &str,
) -> Result<(), OpError> {
    let (chat, rewinding): (String, bool) = conn.query_row(
        "SELECT conversation_id, rewind IS NOT NULL FROM checkpoint_restores WHERE restore_id = ?1",
        [restore_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    if !rewinding {
        return Ok(());
    }

    let chat = ConversationId(parse_uuid(&chat)?);
    let envelope = append(
        conn,
        meta,
        &now(conn)?,
        chat_event(
            chat,
            Event::ConversationRewindInterrupted {
                restore_id: parse_uuid(restore_id)?,
            },
        ),
    )?;

    store_interrupted(conn, chat, envelope.seq)
}
