use std::time::Duration;

use zenro_contract::ids::WorktreeId;
use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree::{WorktreeKind, WorktreeState};
use zenro_contract::worktree_edit::{BranchRenamedReply, RenameBranch};

use crate::git::command::{PUBLISH_STEP, READ_STEP, Tool, run, run_ok};
use crate::git::repo::branch_exists;
use crate::op_error::OpError;
use crate::worktree::branch_name::require_ref;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::guards::require_idle;
use crate::worktree::remove::{Found, find_for_removal};
use crate::worktree::replace::replace_worktree;

/* a tracking ref or a configured upstream means the branch left this machine */
async fn is_pushed(project: &std::path::Path, branch: &str) -> Result<bool, OpError> {
    let key = format!("branch.{branch}.remote");
    let configured = run(Tool::Git, project, &["config", "--get", &key], READ_STEP).await?;
    let pattern = format!("refs/remotes/*/{branch}");
    let remote_refs = run(
        Tool::Git,
        project,
        &["for-each-ref", "--format=%(refname)", &pattern],
        READ_STEP,
    )
    .await?;

    Ok(configured.success || !remote_refs.stdout.trim().is_empty())
}

pub async fn rename_branch(
    ctx: &WorktreeCtx,
    worktree_id: WorktreeId,
    body: RenameBranch,
) -> Result<BranchRenamedReply, OpError> {
    let new_name = body.branch.trim().to_owned();

    require_ref(&new_name)?;

    let Found { worktree, .. } = find_for_removal(ctx, worktree_id).await?;

    let _folder = ctx
        .folders
        .acquire_or_busy(&worktree.path, Duration::from_secs(30))
        .await?;

    let Found {
        worktree, project, ..
    } = find_for_removal(ctx, worktree_id).await?;

    if worktree.kind != WorktreeKind::Folder || worktree.state == WorktreeState::Removed {
        return Err(OpError::invalid("only a live worktree can be renamed"));
    }

    if worktree.pr_number.is_some() {
        return Err(OpError::rejected(
            ErrorCode::Invalid,
            "the branch has a pull request; it cannot be renamed",
        ));
    }

    require_idle(ctx, &worktree).await?;

    if is_pushed(&project, &worktree.branch).await? {
        return Err(OpError::rejected(
            ErrorCode::Invalid,
            "the branch is already pushed; it cannot be renamed",
        ));
    }

    if branch_exists(&project, &new_name).await? {
        return Err(OpError::rejected(
            ErrorCode::Invalid,
            "a branch with that name already exists",
        ));
    }

    run_ok(
        Tool::Git,
        &project,
        &["branch", "-m", &worktree.branch, &new_name],
        PUBLISH_STEP,
    )
    .await?;

    let meta = ctx.store.meta();
    let owner = worktree.conversation_id;
    let name = new_name.clone();
    let facts = ctx
        .store
        .write(move |tx| replace_worktree(tx, meta, &worktree, owner, &name))
        .await?;

    Ok(BranchRenamedReply {
        environment_id: meta.environment_id,
        worktree_id: facts.worktree_id,
        branch: new_name,
    })
}
