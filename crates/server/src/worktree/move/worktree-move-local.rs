use std::path::Path;
use std::time::Duration;

use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree::{WorktreeKind, WorktreeState};
use markhor_contract::worktree_edit::MovedFolderReply;

use crate::conversation::folder::chat_folder;
use crate::git::command::{PUBLISH_STEP, Tool, run_ok};
use crate::op_error::OpError;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::force::write_recovery_ref;
use crate::worktree::guards::require_idle;
use crate::worktree::move_admission::require_project_idle;
use crate::worktree::move_flush::flush_transferred;
use crate::worktree::move_ignored::require_no_ignored_files;
use crate::worktree::move_state::{finish, prepare, require_settled, transferred};
use crate::worktree::move_submodules::require_no_submodules;
use crate::worktree::patch::{
    apply_patch, changes_since, check_untracked, conflicts, copy_untracked, dirty_paths,
};
use crate::worktree::remove::{find_for_removal, prune};
use crate::worktree::root::require_managed;
use crate::worktree::row::live_worktree_of;

/* transfer edits before removing the worktree */
pub async fn move_to_local(
    ctx: &WorktreeCtx,
    chat: ConversationId,
) -> Result<MovedFolderReply, OpError> {
    let found = ctx
        .store
        .read(move |conn| Ok((live_worktree_of(conn, chat)?, chat_folder(conn, chat)?)))
        .await?;
    let (Some(worktree), folder) = found else {
        return Err(OpError::invalid("this chat is not in a worktree"));
    };
    let Some((project_id, project_text)) = folder.project else {
        return Err(OpError::invalid("this chat has no project"));
    };

    if worktree.kind != WorktreeKind::Folder || worktree.state == WorktreeState::Removed {
        return Err(OpError::invalid("this chat is not in a worktree folder"));
    }

    let project = Path::new(&project_text);
    let wait = Duration::from_secs(30);
    /* overlapping folders share admission */
    let _folders = ctx
        .folders
        .acquire_many_or_busy(&[&project_text, &worktree.path], wait)
        .await?;
    let locked_path = worktree.path.clone();
    let found = find_for_removal(ctx, worktree.worktree_id).await?;
    let worktree = found.worktree;
    let attached = ctx
        .store
        .read(move |conn| {
            require_settled(conn, chat)?;

            live_worktree_of(conn, chat)
        })
        .await?;

    if worktree.state == WorktreeState::Removed
        || worktree.path != locked_path
        || attached.as_ref().map(|row| row.worktree_id) != Some(worktree.worktree_id)
    {
        return Err(OpError::invalid("the chat worktree changed while waiting"));
    }

    require_managed(Path::new(&worktree.path), &found.roots)?;
    require_idle(ctx, &worktree).await?;
    require_project_idle(ctx, project_id, &project_text).await?;

    let wt = Path::new(&worktree.path);

    require_no_submodules(wt).await?;
    require_no_ignored_files(wt).await?;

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

    ctx.barriers
        .reach(markhor_adapter_fake::Point::BeforeWorktreeMove)
        .await;

    let (recorded, target) = (worktree.clone(), project_text.clone());

    ctx.store
        .write(move |tx| prepare(tx, chat, &recorded, &target))
        .await?;
    apply_patch(project, &changes.patch, false).await?;
    copy_untracked(wt, project, &changes.untracked)?;
    flush_transferred(project, &changes.paths())?;

    write_recovery_ref(project, wt, worktree.worktree_id).await?;
    ctx.store.write(move |tx| transferred(tx, chat)).await?;
    run_ok(
        Tool::Git,
        project,
        &["worktree", "remove", "--force", &worktree.path],
        PUBLISH_STEP,
    )
    .await?;
    prune(project).await;

    let meta = ctx.store.meta();
    ctx.store.write(move |tx| finish(tx, meta, chat)).await?;

    Ok(MovedFolderReply {
        environment_id: meta.environment_id,
        conversation_id: chat,
        cwd: project_text,
        worktree_id: None,
    })
}
