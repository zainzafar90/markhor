use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::event::Event;
use zenro_contract::ids::{ConversationId, NativeSessionId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::write::{ConversationCreatedReply, CreateConversation};

use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::store::handle::Store;

pub const DEFAULT_TITLE: &str = "New chat";
pub const DEFAULT_MODEL: &str = "default";
const MAX_TITLE_CHARS: usize = 200;

struct Existing {
    request_title: Option<String>,
    request_cwd: Option<String>,
    title: String,
    cwd: String,
    default_model: String,
}

pub async fn create_conversation(
    store: &Store,
    data_dir: &Path,
    body: CreateConversation,
) -> Result<ConversationCreatedReply, OpError> {
    let title = validate_title(body.title.as_deref())?;
    let scratch = data_dir
        .join("scratch")
        .join(body.conversation_id.to_string());
    let meta = store.meta();

    store
        .write(move |tx| {
            let reply = |replayed, title, cwd, default_model| ConversationCreatedReply {
                environment_id: meta.environment_id,
                replayed,
                conversation_id: body.conversation_id,
                title,
                cwd,
                default_model,
            };

            if let Some(existing) = find_existing(tx, body.conversation_id)? {
                if existing.request_title != body.title || existing.request_cwd != body.cwd {
                    return Err(OpError::rejected(
                        ErrorCode::ConversationIdConflict,
                        "conversation_id was already used with a different body",
                    ));
                }

                return Ok(reply(true, existing.title, existing.cwd, existing.default_model));
            }

            let cwd = resolve_cwd(body.cwd.as_deref(), &scratch)?;
            let at = now(tx)?;
            let native_session_id = NativeSessionId(uuid::Uuid::now_v7().to_string());

            tx.execute(
                "INSERT INTO conversations (conversation_id, title, cwd, default_model, request_title,
                     request_cwd, native_session_id, last_activity_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    body.conversation_id.to_string(),
                    title,
                    cwd,
                    DEFAULT_MODEL,
                    body.title,
                    body.cwd,
                    native_session_id.0,
                    at
                ],
            )?;

            let event = Event::ConversationCreated {
                title: title.clone(),
                default_model: DEFAULT_MODEL.to_owned(),
                cwd: cwd.clone(),
            };

            append(tx, meta, &at, conversation_event(body.conversation_id, event))?;

            Ok(reply(false, title, cwd, DEFAULT_MODEL.to_owned()))
        })
        .await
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
    let existing = conn
        .query_row(
            "SELECT request_title, request_cwd, title, cwd, default_model
             FROM conversations WHERE conversation_id = ?1",
            params![id.to_string()],
            |row| {
                Ok(Existing {
                    request_title: row.get(0)?,
                    request_cwd: row.get(1)?,
                    title: row.get(2)?,
                    cwd: row.get(3)?,
                    default_model: row.get(4)?,
                })
            },
        )
        .optional()?;

    Ok(existing)
}

pub fn validate_title(title: Option<&str>) -> Result<String, OpError> {
    let Some(title) = title else {
        return Ok(DEFAULT_TITLE.to_owned());
    };

    let trimmed = title.trim();

    if trimmed.is_empty() || trimmed.chars().count() > MAX_TITLE_CHARS {
        return Err(OpError::invalid("title must be 1 to 200 characters"));
    }

    if trimmed.chars().any(char::is_control) {
        return Err(OpError::invalid(
            "title must not contain control characters",
        ));
    }

    Ok(trimmed.to_owned())
}

fn resolve_cwd(requested: Option<&str>, scratch: &Path) -> Result<String, OpError> {
    let Some(requested) = requested else {
        std::fs::create_dir_all(scratch).map_err(|error| {
            OpError::Persistence(format!("cannot create scratch directory: {error}"))
        })?;

        return path_text(scratch.to_path_buf());
    };

    let path = Path::new(requested);

    if !path.is_absolute() {
        return Err(OpError::invalid("cwd must be an absolute path"));
    }

    let canonical = std::fs::canonicalize(path)
        .map_err(|_| OpError::invalid("cwd must be an existing directory"))?;

    if !canonical.is_dir() {
        return Err(OpError::invalid("cwd must be an existing directory"));
    }

    path_text(canonical)
}

fn path_text(path: PathBuf) -> Result<String, OpError> {
    path.into_os_string()
        .into_string()
        .map_err(|_| OpError::invalid("cwd must be valid UTF-8"))
}
