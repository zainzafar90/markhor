use markhor_contract::event::Event;
use markhor_contract::ids::{ConversationId, RunId};
use rusqlite::{Connection, params};

use crate::journal::append::now;
use crate::op_error::OpError;
use crate::run::record::RunScope;

/* a later cut at this turn's end reads it back */
pub fn store_native_turn(
    conn: &Connection,
    chat: ConversationId,
    run: RunId,
    turn_ref: &str,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT OR REPLACE INTO run_native_turns (run_id, conversation_id, turn_ref)
         VALUES (?1, ?2, ?3)",
        params![run.to_string(), chat.to_string(), turn_ref],
    )?;

    Ok(())
}

pub fn record_native_turn(
    conn: &Connection,
    scope: &RunScope,
    turn_ref: String,
) -> Result<(), OpError> {
    if turn_ref.is_empty() {
        return Ok(());
    }

    store_native_turn(conn, scope.conversation_id, scope.run_id, &turn_ref)?;
    scope.journal(conn, &now(conn)?, Event::RunNativeTurn { turn_ref })
}
