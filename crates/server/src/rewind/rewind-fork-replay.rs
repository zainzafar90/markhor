use markhor_contract::event::{Event, EventEnvelope};
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::rewind::ForkReply;
use rusqlite::{Connection, OptionalExtension, params};

use crate::conversation::create::reply;
use crate::conversation::existing::find_existing;
use crate::op_error::OpError;
use crate::rewind::service::Rewinds;
use crate::store::open::EnvironmentMeta;

/* a resend of the same new id returns the first result */
pub async fn earlier_fork(
    rewinds: &Rewinds,
    chat: ConversationId,
    new_chat: ConversationId,
) -> Result<Option<ForkReply>, OpError> {
    let meta = rewinds.store.meta();

    rewinds
        .store
        .read(move |conn| replayed_fork(conn, meta, chat, new_chat))
        .await
}

fn replayed_fork(
    conn: &Connection,
    meta: EnvironmentMeta,
    chat: ConversationId,
    new_chat: ConversationId,
) -> Result<Option<ForkReply>, OpError> {
    let Some(existing) = find_existing(conn, new_chat)? else {
        return Ok(None);
    };
    let envelope: Option<String> = conn
        .query_row(
            "SELECT envelope FROM journal WHERE conversation_id = ?1 AND type = 'conversation.forked'",
            params![new_chat.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    let forked = match envelope {
        Some(text) => match serde_json::from_str::<EventEnvelope>(&text)?.event {
            Event::ConversationForked(forked) => forked,
            _ => return Err(taken()),
        },
        None => return Err(taken()),
    };

    if forked.source_conversation_id != chat {
        return Err(taken());
    }

    Ok(Some(ForkReply {
        environment_id: meta.environment_id,
        replayed: true,
        created: reply(meta, new_chat, true, existing.stored),
        source_conversation_id: chat,
        copied: forked.copied,
        truncated: forked.truncated,
    }))
}

fn taken() -> OpError {
    OpError::rejected(
        ErrorCode::ConversationIdConflict,
        "conversation_id is already another chat",
    )
}
