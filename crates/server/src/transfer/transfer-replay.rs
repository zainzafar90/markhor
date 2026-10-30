use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use markhor_contract::transfer_link::{ChatMove, MoveDirection, MoveStage, MovedIn, MovedOut};
use rusqlite::{Connection, params};

use crate::handoff::pending::{StoredPending, encode};
use crate::op_error::OpError;
use crate::transfer::blocks_write::insert_moved_blocks;
use crate::transfer::moves::record_moved;

/* moves that settled come back from the journal; a lock in flight does not */
pub const MOVES_RESET: &str = "DELETE FROM chat_moves WHERE stage = 'moved';";

/* the live commit and the journal replay both end here */
pub fn apply_moved_in(
    conn: &Connection,
    chat: ConversationId,
    moved: &MovedIn,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET pending_switch = ?2 WHERE conversation_id = ?1",
        params![
            chat.to_string(),
            encode(Some(&StoredPending::new(moved.pending.clone())))?
        ],
    )?;

    record_moved(
        conn,
        chat,
        &ChatMove {
            transfer_id: moved.transfer_id,
            direction: MoveDirection::From,
            stage: MoveStage::Moved,
            machine: moved.source_name.clone(),
            other_conversation_id: Some(moved.source_conversation_id),
        },
    )
}

pub fn apply_moved_out(
    conn: &Connection,
    chat: ConversationId,
    moved: &MovedOut,
) -> Result<(), OpError> {
    record_moved(
        conn,
        chat,
        &ChatMove {
            transfer_id: moved.transfer_id,
            direction: MoveDirection::To,
            stage: MoveStage::Moved,
            machine: moved.target_name.clone(),
            other_conversation_id: Some(moved.target_conversation_id),
        },
    )
}

/* one arm for the three move events; rebuild calls it in journal order */
pub fn replay_transfer_event(
    conn: &Connection,
    chat: ConversationId,
    event: Event,
) -> Result<(), OpError> {
    match event {
        Event::ConversationBlocksMoved(moved) => {
            insert_moved_blocks(conn, chat, moved.first, &moved.blocks)
        }
        Event::ConversationMovedIn(moved) => apply_moved_in(conn, chat, &moved),
        Event::ConversationMovedOut(moved) => apply_moved_out(conn, chat, &moved),
        other => Err(OpError::Persistence(format!(
            "transfer replay was handed {other:?}"
        ))),
    }
}
