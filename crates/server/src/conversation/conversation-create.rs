use std::path::Path;
use std::sync::Arc;

use markhor_adapter_fake::Barriers;
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{AccountId, ConversationId, ProjectId, WorktreeId};
use markhor_contract::write::{ConversationCreatedReply, ConversationMode, CreateConversation};

use crate::adapter_select::Adapters;
use crate::conversation::acp::acp_choice;
use crate::conversation::admission_path::admission_path;
use crate::conversation::existing::{replay, require_enabled};
use crate::conversation::input::validate_title;
use crate::conversation::new_chat::{NewChat, insert, scratch_stored};
use crate::conversation::project::create_project_chat;
use crate::dispatch::folder_locks::FolderGuard;
use crate::journal::append::now;
use crate::op_error::OpError;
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
    create_conversation_held(ctx, body, None).await
}

/* held: reuse admission taken by the caller */
pub async fn create_conversation_held(
    ctx: &CreateContext<'_>,
    body: CreateConversation,
    held: Option<FolderGuard>,
) -> Result<ConversationCreatedReply, OpError> {
    let title = validate_title(body.title.as_deref())?;

    if body.project_id.is_some() {
        return create_project_chat(ctx, body, title, held).await;
    }

    if body.mode == Some(ConversationMode::Worktree) || body.branch.is_some() {
        return Err(OpError::invalid("a worktree chat needs a project"));
    }

    let harness = body.harness.unwrap_or(ctx.adapters.default_harness());
    let enabled = ctx.adapters.get(harness).is_some();
    /* judged after replay: a removed agent still replays */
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

                let stored = scratch_stored(&data_dir, &NewChat::from(&body), title, harness)?;
                let stored = Stored {
                    acp_agent: acp_agent?,
                    ..stored
                };

                insert(tx, meta, &NewChat::from(&body), &stored, &now(tx)?)?;

                Ok(reply(meta, body.conversation_id, false, stored))
            }),
        )
        .await?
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
