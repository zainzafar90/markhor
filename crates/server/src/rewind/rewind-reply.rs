use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::rewind::RewindReply;
use rusqlite::Connection;
use uuid::Uuid;

use crate::op_error::OpError;
use crate::rewind::rows::{RewindRow, find_rewind, state_of, turn_text};
use crate::rewind::service::Rewinds;
use crate::store::open::EnvironmentMeta;

pub fn reply_for(
    conn: &Connection,
    meta: EnvironmentMeta,
    id: Uuid,
    replayed: bool,
) -> Result<RewindReply, OpError> {
    let row = find_rewind(conn, id)?
        .ok_or_else(|| OpError::Persistence(format!("rewind {id} was not stored")))?;

    reply_of(conn, meta, &row, replayed)
}

pub fn reply_of(
    conn: &Connection,
    meta: EnvironmentMeta,
    row: &RewindRow,
    replayed: bool,
) -> Result<RewindReply, OpError> {
    Ok(RewindReply {
        environment_id: meta.environment_id,
        replayed,
        state: state_of(row),
        text: turn_text(conn, row.drops_run)?,
    })
}

/* a resend of the same id returns the first result */
pub async fn earlier_rewind(
    rewinds: &Rewinds,
    chat: ConversationId,
    id: Uuid,
) -> Result<Option<RewindReply>, OpError> {
    let meta = rewinds.store.meta();

    rewinds
        .store
        .read(move |conn| {
            let Some(row) = find_rewind(conn, id)? else {
                return Ok(None);
            };

            if row.conversation_id != chat {
                return Err(OpError::rejected(
                    ErrorCode::CommandIdConflict,
                    "command_id was already used for another chat",
                ));
            }

            reply_of(conn, meta, &row, true).map(Some)
        })
        .await
}
