use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::chat_settings::{ChatSettings, ChatSettingsReply, Subagents};
use zenro_contract::event::Event;
use zenro_contract::harness::Harness;
use zenro_contract::ids::ConversationId;
use zenro_contract::write::CreateConversation;

use crate::conversation::create::chat_event;
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::store::handle::Store;

/* Codex off until measured; pi has none */
pub fn default_subagents(harness: Harness) -> Subagents {
    match harness {
        Harness::Codex | Harness::Pi => Subagents::Off,
        Harness::Claude | Harness::Opencode | Harness::Fake => Subagents::On,
    }
}

pub fn requested_subagents(body: &CreateConversation, harness: Harness) -> Subagents {
    body.subagents.unwrap_or(default_subagents(harness))
}

pub fn parse_subagents(text: &str) -> Result<Subagents, OpError> {
    match text {
        "on" => Ok(Subagents::On),
        "off" => Ok(Subagents::Off),
        other => Err(OpError::Persistence(format!(
            "stored subagents {other} is unknown"
        ))),
    }
}

/* the same value again journals nothing */
pub async fn change_settings(
    store: &Store,
    conversation_id: ConversationId,
    body: ChatSettings,
) -> Result<ChatSettingsReply, OpError> {
    let meta = store.meta();

    store
        .write(move |tx| {
            let (current, started) = current_settings(tx, conversation_id)?;
            let replayed = current == body.subagents;

            if !replayed {
                tx.execute(
                    "UPDATE conversations SET subagents = ?2 WHERE conversation_id = ?1",
                    params![conversation_id.to_string(), body.subagents.as_str()],
                )?;

                let event = Event::ConversationSettingsChanged {
                    subagents: body.subagents,
                };

                append(tx, meta, &now(tx)?, chat_event(conversation_id, event))?;
            }

            Ok(ChatSettingsReply {
                environment_id: meta.environment_id,
                replayed,
                conversation_id,
                subagents: body.subagents,
                uncached_reread: !replayed && started,
            })
        })
        .await
}

/* started: the agent already holds a cached session */
fn current_settings(conn: &Connection, id: ConversationId) -> Result<(Subagents, bool), OpError> {
    let row: Option<(String, bool)> = conn
        .query_row(
            "SELECT subagents, resume_session_id IS NOT NULL FROM conversations
             WHERE conversation_id = ?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    let Some((subagents, started)) = row else {
        return Err(OpError::not_found("conversation not found"));
    };

    Ok((parse_subagents(&subagents)?, started))
}
