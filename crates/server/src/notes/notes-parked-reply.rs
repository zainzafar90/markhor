use markhor_contract::block::parked_reply_block_id;
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use rusqlite::Connection;

use crate::history::block_write::{BlockRow, insert_block};
use crate::journal::append::{NewEvent, append, next_seq, now};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

/* its own block, outside any run */
pub fn record_parked_reply(
    conn: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    text: String,
) -> Result<(), OpError> {
    if text.trim().is_empty() {
        return Ok(());
    }

    let at = now(conn)?;
    let seq = next_seq(conn)?;
    let block_id = parked_reply_block_id(conversation_id, seq);
    let row = BlockRow {
        block_id: block_id.0.clone(),
        kind: "assistant_text",
        text: Some(text.clone()),
        ..BlockRow::default()
    };

    insert_block(conn, conversation_id, row)?;

    let event = NewEvent {
        conversation_id,
        run_id: None,
        command_id: None,
        event: Event::ConversationParkedReply { block_id, text },
    };
    let envelope = append(conn, meta, &at, event)?;

    if envelope.seq != seq {
        return Err(OpError::Persistence(
            "journal seq moved during a parked reply".to_owned(),
        ));
    }

    Ok(())
}
