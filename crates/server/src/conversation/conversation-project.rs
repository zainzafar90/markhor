use std::path::Path;

use rusqlite::Connection;
use zenro_adapter_fake::Point;
use zenro_contract::acp_agent::AcpAgentId;
use zenro_contract::event::Event;
use zenro_contract::harness::Harness;
use zenro_contract::ids::WorktreeId;
use zenro_contract::project::Project;
use zenro_contract::worktree::{WorktreeFacts, WorktreeKind};
use zenro_contract::write::{ConversationCreatedReply, ConversationMode, CreateConversation};

use crate::conversation::acp::acp_choice;
use crate::conversation::create::{
    CreateContext, DEFAULT_MODEL, Stored, chat_event, insert, reply,
};
use crate::conversation::existing::{replay, require_enabled};
use crate::conversation::settings::requested_subagents;
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::project::row::{find_project, live_project};
use crate::scripts::process::ScriptJob;
use crate::scripts::start::begin_setup;
use crate::store::open::EnvironmentMeta;
use crate::worktree::add::{AddRequest, AddedWorktree, add_worktree};
use crate::worktree::config::{env_copy_of, load_config};
use crate::worktree::reuse::{claim_worktree, require_free};
use crate::worktree::row::insert_worktree;
use crate::worktree::setup_steps::save_copy;

/* worktree: git first, then one transaction */
pub async fn create_project_chat(
    ctx: &CreateContext<'_>,
    body: CreateConversation,
    title: String,
) -> Result<ConversationCreatedReply, OpError> {
    let Some(project_id) = body.project_id else {
        return Err(OpError::invalid("project_id is required here"));
    };

    if body.cwd.is_some() {
        return Err(OpError::invalid(
            "a project chat works in the project; leave cwd null",
        ));
    }

    let meta = ctx.store.meta();
    let lookup = body.clone();
    let (project, harness, earlier, config, copy_paths) = ctx
        .store
        .read(move |conn| {
            let Some(stored) = find_project(conn, project_id)? else {
                return Err(OpError::not_found("project not found"));
            };
            let harness = lookup.harness.unwrap_or(stored.project.default_harness);
            let earlier = replay(conn, meta, &lookup, harness)?;

            if earlier.is_none() && stored.removed {
                return Err(OpError::not_found("project not found"));
            }

            Ok((
                stored.project,
                harness,
                earlier,
                load_config(conn)?,
                env_copy_of(conn, project_id)?,
            ))
        })
        .await?;

    if let Some(reply) = earlier {
        return Ok(reply);
    }

    require_enabled(ctx.adapters.get(harness).is_some(), harness)?;

    let acp_agent = acp_choice(harness, body.acp_agent.as_ref(), ctx.adapters)?;

    let mode = body.mode.unwrap_or(ConversationMode::InFolder);

    if mode != ConversationMode::Worktree && (body.base.is_some() || body.reuse_worktree.is_some())
    {
        return Err(OpError::invalid(
            "base and reuse_worktree need mode worktree",
        ));
    }

    let added = match mode {
        ConversationMode::InFolder => None,
        ConversationMode::Worktree if body.reuse_worktree.is_some() => None,
        ConversationMode::Worktree => {
            let request = AddRequest {
                project: Path::new(&project.path),
                project_id,
                conversation_id: body.conversation_id,
                title: body.title.as_deref(),
                base: body.base.as_deref(),
                config: &config,
                copy_paths: &copy_paths,
            };
            let added = add_worktree(request).await?;

            ctx.barriers.reach(Point::AfterWorktreeAdd).await;

            Some(added)
        }
    };

    let scripts = ctx.scripts.clone();
    let (reply, _) = ctx
        .store
        .write_then(
            move |tx| {
                if let Some(reply) = replay(tx, meta, &body, harness)? {
                    return Ok((reply, None));
                }

                live_project(tx, project_id)?;

                insert_project_chat(tx, meta, (&body, harness, acp_agent), title, project, added)
            },
            /* after commit; failure never blocks the chat */
            move |(_, setup)| {
                if let Some(job) = setup {
                    scripts.launch(job.clone());
                }
            },
        )
        .await?;

    Ok(reply)
}

/* rows and events for one project chat; never commits */
pub fn insert_project_chat(
    tx: &Connection,
    meta: EnvironmentMeta,
    (body, harness, acp_agent): (&CreateConversation, Harness, Option<AcpAgentId>),
    title: String,
    project: Project,
    added: Option<AddedWorktree>,
) -> Result<(ConversationCreatedReply, Option<ScriptJob>), OpError> {
    let at = now(tx)?;
    let reused = match body.reuse_worktree {
        Some(id) => Some(require_free(tx, id, project.project_id)?),
        None => None,
    };
    let fetch = added.as_ref().and_then(|added| added.fetch.clone());
    let copy = added.as_ref().and_then(|added| added.copy.clone());
    let facts = added.map(|added| WorktreeFacts {
        worktree_id: WorktreeId::new_v7(),
        project_id: project.project_id,
        kind: WorktreeKind::Folder,
        path: added.folder,
        branch: added.branch,
        base_branch: added.base_branch,
        base_commit: added.base_commit,
    });
    let cwd = match (&facts, &reused) {
        (Some(facts), _) => facts.path.clone(),
        (None, Some(old)) => old.path.clone(),
        (None, None) => project.path.clone(),
    };
    let mut stored = Stored {
        title,
        cwd,
        default_model: DEFAULT_MODEL.to_owned(),
        harness,
        project_id: Some(project.project_id),
        worktree_id: facts.as_ref().map(|facts| facts.worktree_id),
        subagents: requested_subagents(body, harness),
        acp_agent: acp_agent.clone(),
        account_id: None,
    };

    insert(tx, meta, body, &stored, &at)?;

    let mut setup = None;

    if let Some(facts) = facts {
        insert_worktree(tx, body.conversation_id, &facts, &at)?;
        append(
            tx,
            meta,
            &at,
            chat_event(body.conversation_id, Event::WorktreeCreated(facts)),
        )?;
        save_copy(tx, body.conversation_id, copy.as_ref())?;
        setup = begin_setup(tx, body.conversation_id)?;
    }

    if let Some(old) = &reused {
        let claimed = claim_worktree(tx, meta, old, body.conversation_id)?;

        stored.worktree_id = Some(claimed.worktree_id);
    }

    let mut reply = reply(meta, body.conversation_id, false, stored);

    reply.base_fetch = fetch;

    Ok((reply, setup))
}
