use std::path::Path;
use std::sync::Arc;

use markhor_adapter_fake::Barriers;
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::event::{CreatedFacts, Event};
use markhor_contract::harness::Harness;
use markhor_contract::ids::{AccountId, ConversationId, NativeSessionId, ProjectId, WorktreeId};
use markhor_contract::write::{ConversationCreatedReply, ConversationMode, CreateConversation};
use rusqlite::{Connection, params};

use crate::adapter_select::Adapters;
use crate::conversation::acp::acp_choice;
use crate::conversation::admission_path::admission_path;
use crate::conversation::controls::agent_controls;
use crate::conversation::existing::{replay, require_enabled};
use crate::conversation::input::{resolve_cwd, validate_title};
use crate::conversation::project::create_project_chat;
use crate::conversation::settings::requested_subagents;
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::project::chat::touch_project;
use crate::scripts::runner::ScriptRunner;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;

pub const DEFAULT_MODEL: &str = "default";

pub struct CreateContext<'a> {
    pub store: &'a Store,
    pub data_dir: &'a Path,
    pub adapters: &'a Adapters,
    pub barriers: &'a Arc<Barriers>,
    pub scripts: &'a ScriptRunner,
    pub worktrees: &'a crate::worktree::ctx::WorktreeCtx,
}

pub struct Stored {
    pub title: String,
    pub cwd: String,
    pub default_model: String,
    pub harness: Harness,
    pub project_id: Option<ProjectId>,
    pub worktree_id: Option<WorktreeId>,
    pub subagents: Subagents,
    pub acp_agent: Option<AcpAgentId>,
    /* none: the Default account */
    pub account_id: Option<AccountId>,
}

pub async fn create_conversation(
    ctx: &CreateContext<'_>,
    body: CreateConversation,
) -> Result<ConversationCreatedReply, OpError> {
    let title = validate_title(body.title.as_deref())?;

    if body.project_id.is_some() {
        return create_project_chat(ctx, body, title).await;
    }

    if body.mode == Some(ConversationMode::Worktree) || body.branch.is_some() {
        return Err(OpError::invalid("a worktree chat needs a project"));
    }

    let harness = body.harness.unwrap_or(ctx.adapters.default_harness());
    let enabled = ctx.adapters.get(harness).is_some();
    /* judged after the replay: a removed agent still replays */
    let acp_agent = acp_choice(harness, body.acp_agent.as_ref(), ctx.adapters);
    let data_dir = ctx.data_dir.to_path_buf();
    let meta = ctx.store.meta();

    let admission = admission_path(
        body.cwd.as_deref(),
        &data_dir
            .join("scratch")
            .join(body.conversation_id.to_string()),
    );

    ctx.worktrees
        .folders
        .admit_folders(
            async { Ok(admission.into_iter().collect()) },
            ctx.store.write(move |tx| {
                if let Some(reply) = replay(tx, meta, &body, harness)? {
                    return Ok(reply);
                }

                require_enabled(enabled, harness)?;

                let stored = scratch_stored(&data_dir, &body, title, harness)?;
                let stored = Stored {
                    acp_agent: acp_agent?,
                    ..stored
                };

                insert(tx, meta, &body, &stored, &now(tx)?)?;

                Ok(reply(meta, body.conversation_id, false, stored))
            }),
        )
        .await?
}

pub fn scratch_stored(
    data_dir: &Path,
    body: &CreateConversation,
    title: String,
    harness: Harness,
) -> Result<Stored, OpError> {
    let scratch = data_dir
        .join("scratch")
        .join(body.conversation_id.to_string());

    Ok(Stored {
        cwd: resolve_cwd(body.cwd.as_deref(), &scratch)?,
        title,
        default_model: DEFAULT_MODEL.to_owned(),
        harness,
        project_id: None,
        worktree_id: None,
        subagents: requested_subagents(body, harness),
        acp_agent: None,
        account_id: None,
    })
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
             request_cwd, native_session_id, last_activity_at, harness, project_id, subagents,
             permission_mode, acp_agent, account_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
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
            stored.subagents.as_str(),
            agent_controls(stored.harness).native_mode.as_str(),
            stored.acp_agent.as_ref().map(AcpAgentId::as_str),
            stored.account_id.map(|id| id.to_string()),
        ],
    )?;

    let event = Event::ConversationCreated(CreatedFacts {
        title: stored.title.clone(),
        default_model: stored.default_model.clone(),
        cwd: stored.cwd.clone(),
        harness: stored.harness,
        project_id: stored.project_id,
        subagents: stored.subagents,
        acp_agent: stored.acp_agent.clone(),
        account_id: stored.account_id,
    });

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
        subagents: stored.subagents,
        acp_agent: stored.acp_agent,
        base_fetch: None,
    }
}

pub use crate::conversation::event::chat_event;
