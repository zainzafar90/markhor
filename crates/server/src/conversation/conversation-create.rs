use std::path::Path;
use std::sync::Arc;

use rusqlite::{Connection, params};
use zenro_adapter_fake::Barriers;
use zenro_contract::event::Event;
use zenro_contract::harness::Harness;
use zenro_contract::ids::{ConversationId, NativeSessionId, ProjectId, WorktreeId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::write::{ConversationCreatedReply, ConversationMode, CreateConversation};

use crate::adapter_select::Adapters;
use crate::conversation::existing::find_existing;
use crate::conversation::input::{resolve_cwd, validate_title};
use crate::conversation::project::create_project_chat;
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::project::chat::touch_project;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;

pub const DEFAULT_MODEL: &str = "default";

pub struct CreateContext<'a> {
    pub store: &'a Store,
    pub data_dir: &'a Path,
    pub adapters: &'a Adapters,
    pub barriers: &'a Arc<Barriers>,
}

pub struct Stored {
    pub title: String,
    pub cwd: String,
    pub default_model: String,
    pub harness: Harness,
    pub project_id: Option<ProjectId>,
    pub worktree_id: Option<WorktreeId>,
}

pub async fn create_conversation(
    ctx: &CreateContext<'_>,
    body: CreateConversation,
) -> Result<ConversationCreatedReply, OpError> {
    let title = validate_title(body.title.as_deref())?;

    if body.project_id.is_some() {
        return create_project_chat(ctx, body, title).await;
    }

    if body.mode == Some(ConversationMode::Worktree) {
        return Err(OpError::invalid("a worktree chat needs a project"));
    }

    let harness = body.harness.unwrap_or(ctx.adapters.default_harness());
    let enabled = ctx.adapters.get(harness).is_some();
    let scratch = ctx
        .data_dir
        .join("scratch")
        .join(body.conversation_id.to_string());
    let meta = ctx.store.meta();

    ctx.store
        .write(move |tx| {
            if let Some(reply) = replay(tx, meta, &body, harness)? {
                return Ok(reply);
            }

            require_enabled(enabled, harness)?;

            let stored = Stored {
                cwd: resolve_cwd(body.cwd.as_deref(), &scratch)?,
                title,
                default_model: DEFAULT_MODEL.to_owned(),
                harness,
                project_id: None,
                worktree_id: None,
            };

            insert(tx, meta, &body, &stored, &now(tx)?)?;

            Ok(reply(meta, body.conversation_id, false, stored))
        })
        .await
}

/* same id: same body replays, else conflict */
pub fn replay(
    conn: &Connection,
    meta: EnvironmentMeta,
    body: &CreateConversation,
    harness: Harness,
) -> Result<Option<ConversationCreatedReply>, OpError> {
    let Some(existing) = find_existing(conn, body.conversation_id)? else {
        return Ok(None);
    };
    let same = existing.request_title == body.title
        && existing.request_cwd == body.cwd
        && existing.stored.harness == harness
        && existing.stored.project_id == body.project_id
        && existing.mode == body.mode.unwrap_or(ConversationMode::InFolder);

    if !same {
        return Err(OpError::rejected(
            ErrorCode::ConversationIdConflict,
            "conversation_id was already used with a different body",
        ));
    }

    Ok(Some(reply(
        meta,
        body.conversation_id,
        true,
        existing.stored,
    )))
}

pub fn require_enabled(enabled: bool, harness: Harness) -> Result<(), OpError> {
    if enabled {
        return Ok(());
    }

    Err(OpError::rejected(
        ErrorCode::Unsupported,
        format!(
            "harness {} is not enabled on this server; nothing was stored",
            harness.as_str()
        ),
    ))
}

/* the row and conversation.created; never commits */
pub fn insert(
    conn: &Connection,
    meta: EnvironmentMeta,
    body: &CreateConversation,
    stored: &Stored,
    at: &str,
) -> Result<(), OpError> {
    let native_session_id = NativeSessionId(uuid::Uuid::now_v7().to_string());

    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model, request_title,
             request_cwd, native_session_id, last_activity_at, harness, project_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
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
            stored.project_id.map(|id| id.to_string()),
        ],
    )?;

    let event = Event::ConversationCreated {
        title: stored.title.clone(),
        default_model: stored.default_model.clone(),
        cwd: stored.cwd.clone(),
        harness: stored.harness,
        project_id: stored.project_id,
    };

    append(conn, meta, at, chat_event(body.conversation_id, event))?;
    touch_project(conn, body.conversation_id, at)
}

pub fn reply(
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
        project_id: stored.project_id,
        worktree_id: stored.worktree_id,
    }
}

pub fn chat_event(conversation_id: ConversationId, event: Event) -> NewEvent {
    NewEvent {
        conversation_id,
        run_id: None,
        command_id: None,
        event,
    }
}
