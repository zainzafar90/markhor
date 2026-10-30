use markhor_contract::command::{CommandKind, SubmitCommand};
use markhor_contract::context_window::is_compact_command;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use rusqlite::Connection;

use crate::handoff::brief::Built;
use crate::handoff::build::prepare;
use crate::handoff::dispatch::{TOO_LONG_TEXT, home_dir};
use crate::op_error::OpError;

pub const COMPACT_TEXT: &str =
    "Send a normal message first: the new agent needs the earlier conversation as text";

/* the first send after a pick: refuse what cannot be handed over */
pub fn admit_first_send(
    conn: &Connection,
    chat: ConversationId,
    body: &SubmitCommand,
) -> Result<(), OpError> {
    if body.kind != CommandKind::QueueNext {
        return Ok(());
    }

    if is_compact_command(&body.text) {
        return Err(OpError::invalid(COMPACT_TEXT));
    }

    let prepared = prepare(conn, chat, None, &home_dir()?)?;

    match prepared.map(|prepared| prepared.built) {
        Some(Built::TooLong) => Err(OpError::rejected(ErrorCode::HandoffTooLong, TOO_LONG_TEXT)),
        _ => Ok(()),
    }
}
