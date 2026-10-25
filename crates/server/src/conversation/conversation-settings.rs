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

const MAX_MODEL_LEN: usize = 128;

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

/* an argv value: no leading dash */
pub fn valid_model_name(name: &str) -> Result<String, OpError> {
    let allowed = |c: char| c.is_ascii_alphanumeric() || "._:/@[]-".contains(c);
    let valid = !name.is_empty()
        && name.len() <= MAX_MODEL_LEN
        && !name.starts_with('-')
        && name.chars().all(allowed);

    if !valid {
        return Err(OpError::invalid(format!(
            "default_model must be 1 to {MAX_MODEL_LEN} of A-Z a-z 0-9 . _ : / @ [ ] -, not starting with -"
        )));
    }

    Ok(name.to_owned())
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Current {
    subagents: Subagents,
    default_model: String,
}

/* the same values again journal nothing */
pub async fn change_settings(
    store: &Store,
    conversation_id: ConversationId,
    body: ChatSettings,
) -> Result<ChatSettingsReply, OpError> {
    if body.subagents.is_none() && body.default_model.is_none() {
        return Err(OpError::invalid("settings body changes nothing"));
    }

    let model = body
        .default_model
        .as_deref()
        .map(valid_model_name)
        .transpose()?;
    let meta = store.meta();

    store
        .write(move |tx| {
            let (current, started) = current_settings(tx, conversation_id)?;
            let next = Current {
                subagents: body.subagents.unwrap_or(current.subagents),
                default_model: model.unwrap_or_else(|| current.default_model.clone()),
            };
            let replayed = current == next;

            if !replayed {
                tx.execute(
                    "UPDATE conversations SET subagents = ?2, default_model = ?3
                     WHERE conversation_id = ?1",
                    params![
                        conversation_id.to_string(),
                        next.subagents.as_str(),
                        next.default_model
                    ],
                )?;

                let event = Event::ConversationSettingsChanged {
                    subagents: next.subagents,
                    default_model: next.default_model.clone(),
                };

                append(tx, meta, &now(tx)?, chat_event(conversation_id, event))?;
            }

            Ok(ChatSettingsReply {
                environment_id: meta.environment_id,
                replayed,
                conversation_id,
                subagents: next.subagents,
                default_model: next.default_model,
                uncached_reread: !replayed && started,
            })
        })
        .await
}

/* started: the agent already holds a cached session */
fn current_settings(conn: &Connection, id: ConversationId) -> Result<(Current, bool), OpError> {
    let row: Option<(String, String, bool)> = conn
        .query_row(
            "SELECT subagents, default_model, resume_session_id IS NOT NULL FROM conversations
             WHERE conversation_id = ?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;

    let Some((subagents, default_model, started)) = row else {
        return Err(OpError::not_found("conversation not found"));
    };
    let current = Current {
        subagents: parse_subagents(&subagents)?,
        default_model,
    };

    Ok((current, started))
}
