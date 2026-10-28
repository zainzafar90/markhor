use std::path::Path;
use std::time::Duration;

use zenro_contract::ids::ConversationId;
use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree::{WorktreeKind, WorktreeState};
use zenro_contract::worktree_edit::{FolderChanged, MovedFolderReply};

use crate::command::active::active_run;
use crate::conversation::folder::chat_folder;
use crate::git::command::{PUBLISH_STEP, Tool, run_ok};
use crate::op_error::OpError;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::folder::change_folder;
use crate::worktree::force::write_recovery_ref;
use crate::worktree::guards::live_reasons;
use crate::worktree::patch::{
    apply_patch, changes_since, check_untracked, conflicts, copy_untracked, dirty_paths,
};
use crate::worktree::remove::prune;
use crate::worktree::row::{change_state, live_worktree_of};

/* the worktree's edits land in the project checkout, then the folder goes */
pub async fn move_to_local(
    ctx: &WorktreeCtx,
    chat: ConversationId,
) -> Result<MovedFolderReply, OpError> {
    let found = ctx
        .store
        .read(move |conn| {
            Ok((
                live_worktree_of(conn, chat)?,
                chat_folder(conn, chat)?,
                active_run(conn, chat)?,
            ))
        })
        .await?;
    let (Some(worktree), folder, running) = found else {
        return Err(OpError::invalid("this chat is not in a worktree"));
    };
    let Some((_, project_text)) = folder.project else {
        return Err(OpError::invalid("this chat has no project"));
    };

    if worktree.kind != WorktreeKind::Folder || worktree.state == WorktreeState::Removed {
        return Err(OpError::invalid("this chat is not in a worktree folder"));
    }

    if running.is_some() {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            "a run is active in this chat",
        ));
    }

    let blockers = live_reasons(ctx, &worktree).await?;

    if !blockers.is_empty() {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            format!("the worktree is in use: {blockers:?}"),
        ));
    }

    let project = Path::new(&project_text);
    let wait = Duration::from_secs(30);
    let _project_lock = ctx.folders.acquire_or_busy(&project_text, wait).await?;
    /* a folder inside the project is already covered by its lock */
    let _worktree_lock = match Path::new(&worktree.path).starts_with(project) {
        true => None,
        false => Some(ctx.folders.acquire_or_busy(&worktree.path, wait).await?),
    };
    let wt = Path::new(&worktree.path);
    let changes = changes_since(wt, &worktree.base_commit).await?;
    let clash = conflicts(&changes.paths(), &dirty_paths(project).await?);

    if !clash.is_empty() {
        return Err(OpError::rejected(
            ErrorCode::FileConflict,
            format!(
                "the checkout has edits to the same files: {}",
                clash.join(", ")
            ),
        ));
    }

    check_untracked(wt, project, &changes.untracked)?;
    apply_patch(project, &changes.patch, false).await?;
    copy_untracked(wt, project, &changes.untracked)?;

    write_recovery_ref(project, wt, worktree.worktree_id).await?;
    run_ok(
        Tool::Git,
        project,
        &["worktree", "remove", "--force", &worktree.path],
        PUBLISH_STEP,
    )
    .await?;
    prune(project).await;

    let meta = ctx.store.meta();
    let change = FolderChanged {
        previous_cwd: worktree.path.clone(),
        cwd: project_text.clone(),
        worktree_id: None,
    };

    ctx.store
        .write(move |tx| {
            change_state(tx, meta, &worktree, WorktreeState::Removed)?;

            change_folder(tx, meta, chat, change)
        })
        .await?;

    Ok(MovedFolderReply {
        environment_id: meta.environment_id,
        conversation_id: chat,
        cwd: project_text,
        worktree_id: None,
    })
}
