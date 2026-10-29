use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::ids::ConversationId;
use zenro_contract::reply::ErrorCode;
use zenro_contract::session_import::{ImportSession, SessionImportedReply};

use crate::import::list::chat_for;
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

/* same key replays; same session opens the first chat */
pub fn earlier_import(
    conn: &Connection,
    meta: EnvironmentMeta,
    body: &ImportSession,
) -> Result<Option<SessionImportedReply>, OpError> {
    let key: Option<(String, String)> = conn
        .query_row(
            "SELECT harness, native_session_id FROM imported_sessions WHERE conversation_id = ?1",
            params![body.conversation_id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let reply = |conversation_id: ConversationId, replayed: bool| SessionImportedReply {
        environment_id: meta.environment_id,
        conversation_id,
        already_imported: !replayed,
        replayed,
    };

    if let Some((harness, native)) = key {
        if harness != body.harness.as_str() || native != body.native_session_id.0 {
            return Err(OpError::rejected(
                ErrorCode::ConversationIdConflict,
                "conversation_id was already used for another session",
            ));
        }

        return Ok(Some(reply(body.conversation_id, true)));
    }

    let taken = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM conversations WHERE conversation_id = ?1)",
        params![body.conversation_id.to_string()],
        |row| row.get::<_, bool>(0),
    )?;

    if taken {
        return Err(OpError::rejected(
            ErrorCode::ConversationIdConflict,
            "conversation_id is already a chat",
        ));
    }

    let existing = chat_for(conn, body.harness, &body.native_session_id.0)?;

    Ok(existing.map(|conversation_id| reply(conversation_id, false)))
}
