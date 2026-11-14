use markhor_contract::block::parked_reply_block_id;
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use rusqlite::Connection;

use crate::history::block_write::{BlockRow, insert_block};
use crate::journal::append::{NewEvent, append, next_seq, now};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

pub const WAKEUP_LOST_TEXT: &str =
    "The agent's scheduled wake-up was lost: its process ended before the time.";

/* a quiet notice block, outside any run */
pub fn record_wakeup_lost(
    conn: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
) -> Result<(), OpError> {
    let at = now(conn)?;
    let seq = next_seq(conn)?;
    let block_id = parked_reply_block_id(conversation_id, seq);
    let row = BlockRow {
        block_id: block_id.0.clone(),
        kind: "notice",
        text: Some(WAKEUP_LOST_TEXT.to_owned()),
        ..BlockRow::default()
    };

    insert_block(conn, conversation_id, row)?;

    let event = NewEvent {
        conversation_id,
        run_id: None,
        command_id: None,
        event: Event::ConversationParkedTool {
            block_id,
            text: WAKEUP_LOST_TEXT.to_owned(),
        },
    };
    let envelope = append(conn, meta, &at, event)?;

    if envelope.seq != seq {
        return Err(OpError::Persistence(
            "journal seq moved during a lost wake-up note".to_owned(),
        ));
    }

    Ok(())
}
