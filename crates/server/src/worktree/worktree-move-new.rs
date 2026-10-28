use std::path::Path;
use std::time::Duration;

use rusqlite::params;
use zenro_contract::event::Event;
use zenro_contract::ids::{ConversationId, WorktreeId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree::{WorktreeFacts, WorktreeKind};
use zenro_contract::worktree_edit::{FolderChanged, MovedFolderReply};

use crate::command::active::active_run;
use crate::conversation::create::chat_event;
use crate::conversation::folder::chat_folder;
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::worktree::add::{AddRequest, add_worktree};
use crate::worktree::config::{env_copy_of, load_config};
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::discard::discard_worktree;
use crate::worktree::folder::change_folder;
use crate::worktree::patch::{apply_patch, changes_since, copy_untracked, remove_untracked};
use crate::worktree::row::{insert_worktree, live_worktree_of};

/* other open chats using this very checkout */
fn shares_checkout(
    conn: &rusqlite::Connection,
    chat: ConversationId,
    project: &str,
) -> Result<bool, OpError> {
    let others: i64 = conn.query_row(
        "SELECT COUNT(*) FROM conversations
         WHERE cwd = ?2 AND conversation_id <> ?1 AND archived_at IS NULL",
        params![chat.to_string(), project],
        |row| row.get(0),
    )?;

    Ok(others > 0)
}

/* a new worktree from HEAD takes the checkout's edits; the checkout is cleaned after */
pub async fn move_to_worktree(
    ctx: &WorktreeCtx,
    chat: ConversationId,
) -> Result<MovedFolderReply, OpError> {
    let found = ctx
        .store
        .read(move |conn| {
            let folder = chat_folder(conn, chat)?;
            let title: String = conn.query_row(
                "SELECT title FROM conversations WHERE conversation_id = ?1",
                params![chat.to_string()],
                |row| row.get(0),
            )?;
            let shared = shares_checkout(conn, chat, &folder.cwd)?;
            let paths = match &folder.project {
                Some((project, _)) => env_copy_of(conn, *project)?,
                None => Vec::new(),
            };

            Ok((
                live_worktree_of(conn, chat)?,
                folder,
                (title, shared, paths),
                active_run(conn, chat)?,
                load_config(conn)?,
            ))
        })
        .await?;
    let (live, folder, (title, shared, copy_paths), running, config) = found;
    let Some((project_id, project_text)) = folder.project else {
        return Err(OpError::invalid("this chat has no project"));
    };

    if live.is_some_and(|worktree| worktree.kind == WorktreeKind::Folder) {
        return Err(OpError::invalid("this chat is already in a worktree"));
    }

    if folder.cwd != project_text {
        return Err(OpError::invalid("this chat is not in the project checkout"));
    }

    if running.is_some() {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            "a run is active in this chat",
        ));
    }

    let project = Path::new(&project_text);
    let _project_lock = ctx
        .folders
        .acquire_or_busy(&project_text, Duration::from_secs(30))
        .await?;
    let changes = changes_since(project, "HEAD").await?;

    if shared && !changes.paths().is_empty() {
        return Err(OpError::rejected(
            ErrorCode::GitBusy,
            "another open chat uses this checkout and it has edits",
        ));
    }

    let request = AddRequest {
        project,
        project_id,
        conversation_id: chat,
        title: Some(&title),
        base: None,
        config: &config,
        copy_paths: &copy_paths,
    };
    let added = add_worktree(request).await?;
    let target = Path::new(&added.folder);
    let applied = apply_patch(target, &changes.patch, false).await;
    let copied = applied.and_then(|()| copy_untracked(project, target, &changes.untracked));

    if let Err(error) = copied {
        discard_worktree(project, &added).await;

        return Err(error);
    }

    let meta = ctx.store.meta();
    let facts = WorktreeFacts {
        worktree_id: WorktreeId::new_v7(),
        project_id,
        kind: WorktreeKind::Folder,
        path: added.folder.clone(),
        branch: added.branch,
        base_branch: added.base_branch,
        base_commit: added.base_commit,
    };
    let (recorded, worktree_id) = (facts.clone(), facts.worktree_id);
    let change = FolderChanged {
        previous_cwd: project_text.clone(),
        cwd: added.folder.clone(),
        worktree_id: Some(worktree_id),
    };

    ctx.store
        .write(move |tx| {
            let at = now(tx)?;

            insert_worktree(tx, chat, &recorded, &at)?;
            append(
                tx,
                meta,
                &at,
                chat_event(chat, Event::WorktreeCreated(recorded.clone())),
            )?;

            change_folder(tx, meta, chat, change)
        })
        .await?;

    revert_checkout(project, &changes.patch, &changes.untracked).await;

    Ok(MovedFolderReply {
        environment_id: meta.environment_id,
        conversation_id: chat,
        cwd: added.folder,
        worktree_id: Some(worktree_id),
    })
}

/* the edits now live in the worktree; a failed revert leaves a copy, not a loss */
async fn revert_checkout(project: &Path, patch: &str, untracked: &[String]) {
    if let Err(error) = apply_patch(project, patch, true).await {
        tracing::warn!(%error, "checkout edits not reverted after the move");

        return;
    }

    remove_untracked(project, untracked);
}
