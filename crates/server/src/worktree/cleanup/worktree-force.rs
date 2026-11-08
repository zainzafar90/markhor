use std::path::Path;

use markhor_contract::ids::WorktreeId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree::{WorktreeKind, WorktreeState};
use markhor_contract::worktree_edit::{ForceRemove, ForceRemoveReply};

use crate::git::command::{PUBLISH_STEP, Tool, run_ok};
use crate::git::repo::{branch_exists, commit_of};
use crate::op_error::OpError;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::guards::live_reasons;
use crate::worktree::move_ignored::require_no_ignored_files;
use crate::worktree::move_submodules::require_no_submodules;
use crate::worktree::remove::{Found, find_for_removal, mark_removed, prune};
use crate::worktree::root::require_managed;
use crate::worktree::status::{uncommitted_of, unpushed_of};

pub fn recovery_ref(worktree_id: WorktreeId) -> String {
    format!("refs/markhor/recovery/{worktree_id}")
}

/* keep commits reachable after folder and branch removal */
pub async fn write_recovery_ref(
    project: &Path,
    dir: &Path,
    worktree_id: WorktreeId,
) -> Result<String, OpError> {
    let head = commit_of(dir, "HEAD").await?;
    let name = recovery_ref(worktree_id);

    run_ok(
        Tool::Git,
        project,
        &["update-ref", &name, &head],
        PUBLISH_STEP,
    )
    .await?;

    Ok(name)
}

/* discard only confirmed files and commits */
pub async fn force_remove(
    ctx: &WorktreeCtx,
    worktree_id: WorktreeId,
    confirmed: ForceRemove,
) -> Result<ForceRemoveReply, OpError> {
    let initial = find_for_removal(ctx, worktree_id).await?;
    let _folder = ctx
        .folders
        .acquire_or_busy(&initial.worktree.path, std::time::Duration::from_secs(30))
        .await?;
    let Found {
        worktree,
        project,
        roots,
    } = find_for_removal(ctx, worktree_id).await?;

    if worktree.path != initial.worktree.path {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            "the worktree folder changed; reload before removing it",
        ));
    }

    if worktree.kind != WorktreeKind::Folder || worktree.state == WorktreeState::Removed {
        return Err(OpError::invalid(
            "only a live worktree folder can be forced",
        ));
    }

    require_confirmation(&worktree.branch, confirmed.confirmation.as_deref())?;

    let dir = Path::new(&worktree.path);

    require_managed(dir, &roots)?;

    let blockers = live_reasons(ctx, &worktree).await?;

    if !blockers.is_empty() {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            format!("the worktree is in use: {blockers:?}"),
        ));
    }

    require_no_submodules(dir).await?;
    require_no_ignored_files(dir).await?;

    let (files, commits) = (
        uncommitted_of(&worktree).await?,
        unpushed_of(&worktree).await?,
    );

    if (files, commits) != (confirmed.uncommitted, confirmed.unpushed) {
        return Err(OpError::rejected(
            ErrorCode::ConfirmRequired,
            format!("this would lose {files} files and {commits} commits; confirm again"),
        ));
    }

    let recovery = write_recovery_ref(&project, dir, worktree_id).await?;

    run_ok(
        Tool::Git,
        &project,
        &["worktree", "remove", "--force", &worktree.path],
        PUBLISH_STEP,
    )
    .await?;

    if branch_exists(&project, &worktree.branch).await? {
        run_ok(
            Tool::Git,
            &project,
            &["branch", "-D", &worktree.branch],
            PUBLISH_STEP,
        )
        .await?;
    }

    prune(&project).await;
    mark_removed(&ctx.store, worktree).await?;

    Ok(ForceRemoveReply {
        environment_id: ctx.store.meta().environment_id,
        worktree_id,
        recovery_ref: recovery,
    })
}

pub fn require_confirmation(branch: &str, confirmation: Option<&str>) -> Result<(), OpError> {
    if confirmation != Some(branch) {
        return Err(OpError::rejected(
            ErrorCode::ConfirmRequired,
            "type the exact branch name to confirm permanent removal",
        ));
    }

    Ok(())
}

#[cfg(test)]
#[path = "worktree-force-tests.rs"]
mod tests;
