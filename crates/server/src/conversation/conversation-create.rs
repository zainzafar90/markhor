use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::event::Event;
use zenro_contract::harness::Harness;
use zenro_contract::ids::{ConversationId, NativeSessionId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::write::{ConversationCreatedReply, CreateConversation};

use crate::adapter_select::Adapters;
use crate::command::receipt::parse_harness;
use crate::conversation::input::{reject_project_chat, resolve_cwd, validate_title};
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;

pub const DEFAULT_MODEL: &str = "default";

struct Stored {
    title: String,
    cwd: String,
    default_model: String,
    harness: Harness,
}

struct Existing {
    request_title: Option<String>,
    request_cwd: Option<String>,
    stored: Stored,
}

pub async fn create_conversation(
    store: &Store,
    data_dir: &Path,
    adapters: &Adapters,
    body: CreateConversation,
) -> Result<ConversationCreatedReply, OpError> {
    reject_project_chat(&body)?;

    let title = validate_title(body.title.as_deref())?;
    let harness = body.harness.unwrap_or(adapters.default_harness());
    let enabled = adapters.get(harness).is_some();
    let scratch = data_dir
        .join("scratch")
        .join(body.conversation_id.to_string());
    let meta = store.meta();

    store
        .write(move |tx| {
            if let Some(existing) = find_existing(tx, body.conversation_id)? {
                let same = existing.request_title == body.title
                    && existing.request_cwd == body.cwd
                    && existing.stored.harness == harness;

                if !same {
                    return Err(OpError::rejected(
                        ErrorCode::ConversationIdConflict,
                        "conversation_id was already used with a different body",
                    ));
                }

                return Ok(reply(meta, body.conversation_id, true, existing.stored));
            }

            if !enabled {
                return Err(OpError::rejected(
                    ErrorCode::Unsupported,
                    format!(
                        "harness {} is not enabled on this server; nothing was stored",
                        harness.as_str()
                    ),
                ));
            }

            let stored = Stored {
                cwd: resolve_cwd(body.cwd.as_deref(), &scratch)?,
                title,
                default_model: DEFAULT_MODEL.to_owned(),
                harness,
            };

            insert(tx, meta, &body, &stored)?;

            Ok(reply(meta, body.conversation_id, false, stored))
        })
        .await
}

fn insert(
    conn: &Connection,
    meta: EnvironmentMeta,
    body: &CreateConversation,
    stored: &Stored,
) -> Result<(), OpError> {
    let at = now(conn)?;
    let native_session_id = NativeSessionId(uuid::Uuid::now_v7().to_string());

    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model, request_title,
             request_cwd, native_session_id, last_activity_at, harness)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            body.conversation_id.to_string(),
            stored.title,
            stored.cwd,
            stored.default_model,
            body.title,
            body.cwd,
            native_session_id.0,
            at,
            stored.harness.as_str(),
        ],
    )?;

    let event = Event::ConversationCreated {
        title: stored.title.clone(),
        default_model: stored.default_model.clone(),
        cwd: stored.cwd.clone(),
        harness: stored.harness,
        project_id: None,
    };

    append(
        conn,
        meta,
        &at,
        conversation_event(body.conversation_id, event),
    )?;

    Ok(())
}

fn reply(
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    replayed: bool,
    stored: Stored,
) -> ConversationCreatedReply {
    ConversationCreatedReply {
        environment_id: meta.environment_id,
        replayed,
        conversation_id,
        title: stored.title,
        cwd: stored.cwd,
        default_model: stored.default_model,
        harness: stored.harness,
        project_id: None,
        worktree_id: None,
    }
}

fn conversation_event(conversation_id: ConversationId, event: Event) -> NewEvent {
    NewEvent {
        conversation_id,
        run_id: None,
        command_id: None,
        event,
    }
}

fn find_existing(conn: &Connection, id: ConversationId) -> Result<Option<Existing>, OpError> {
    let row = conn
        .query_row(
            "SELECT request_title, request_cwd, title, cwd, default_model, harness
             FROM conversations WHERE conversation_id = ?1",
            params![id.to_string()],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get::<_, String>(5)?,
                ))
            },
        )
        .optional()?;

    let Some((request_title, request_cwd, title, cwd, default_model, harness)) = row else {
        return Ok(None);
    };

    Ok(Some(Existing {
        request_title,
        request_cwd,
        stored: Stored {
            title,
            cwd,
            default_model,
            harness: parse_harness(&harness)?,
        },
    }))
}
