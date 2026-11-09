use std::path::Path;

use markhor_adapter_fake::Point;
use markhor_contract::write::{ConversationCreatedReply, ConversationMode, CreateConversation};

use crate::conversation::acp::acp_choice;
use crate::conversation::create::CreateContext;
use crate::conversation::existing::{replay, require_enabled};
pub use crate::conversation::project_insert::insert_project_chat;
use crate::dispatch::folder_locks::FolderGuard;
use crate::op_error::OpError;
use crate::project::defaults::chat_acp_agent;
use crate::project::row::{find_project, live_project};
use crate::worktree::add::{AddRequest, add_named_worktree};
use crate::worktree::config::{env_copy_of, load_config};
use crate::worktree::new_chats::{new_chats_of, with_defaults};

/* worktree: git first, then one transaction */
/* held: reuse admission taken by the caller */
pub async fn create_project_chat(
    ctx: &CreateContext<'_>,
    body: CreateConversation,
    title: String,
    held: Option<FolderGuard>,
) -> Result<ConversationCreatedReply, OpError> {
    crate::conversation::worktree_branch::require_new_worktree(&body)?;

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
    let (project, harness, earlier, config, copy_paths, defaults) = ctx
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
                new_chats_of(conn, project_id)?,
            ))
        })
        .await?;

    if let Some(reply) = earlier {
        return Ok(reply);
    }

    require_enabled(ctx.adapters.get(harness).is_some(), harness)?;

    let requested = chat_acp_agent(body.acp_agent.as_ref(), harness, &project);
    let acp_agent = acp_choice(harness, requested.as_ref(), ctx.adapters)?;
    let body = with_defaults(body, defaults);

    let mode = body.mode.unwrap_or(ConversationMode::InFolder);

    if mode != ConversationMode::Worktree && (body.base.is_some() || body.reuse_worktree.is_some())
    {
        return Err(OpError::invalid(
            "base and reuse_worktree need mode worktree",
        ));
    }

    let admitted = match held {
        Some(guard) => Ok(Some(guard)),
        None => {
            crate::worktree::reuse::admit_reuse(ctx.worktrees, body.reuse_worktree, project_id)
                .await
        }
    };
    let _reuse_lock = match admitted {
        Ok(guard) => guard,
        Err(error) => {
            let retry = body.clone();

            if let Some(reply) = ctx
                .store
                .read(move |conn| replay(conn, meta, &retry, harness))
                .await?
            {
                return Ok(reply);
            }

            return Err(error);
        }
    };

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
            let added = add_named_worktree(request, body.branch.as_deref()).await?;

            ctx.barriers.reach(Point::AfterWorktreeAdd).await;

            Some(added)
        }
    };

    let admission = added
        .as_ref()
        .map(|added| added.folder.clone())
        .unwrap_or_else(|| project.path.clone());
    let rollback = added.clone().filter(|added| added.created);
    let project_path = project.path.clone();
    let scripts = ctx.scripts.clone();
    let reusing = body.reuse_worktree.is_some();
    let writing = ctx.store.write_then(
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
    );
    let result = if reusing {
        writing.await
    } else {
        ctx.worktrees
            .folders
            .admit_folders(async { Ok(vec![admission]) }, writing)
            .await
            .and_then(|result| result)
    };

    let (reply, _) = match result {
        Ok(reply) => reply,
        Err(error) => {
            if let Some(added) = rollback {
                crate::worktree::add_rollback::rollback_created(
                    ctx.worktrees,
                    Path::new(&project_path),
                    &added,
                )
                .await?;
            }

            return Err(error);
        }
    };

    Ok(reply)
}
