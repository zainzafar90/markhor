/* ported from T3 Code (MIT): apps/server/src/vcs/GitVcsDriverCore.ts refreshCheckedOutBranch */
use std::path::Path;

use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree::{Worktree, WorktreeState};

use crate::dispatch::folder_locks::FolderGuard;
use crate::git::command::{PUBLISH_STEP, READ_STEP, Tool, ToolError, run};
use crate::git::repo::{commit_of, current_branch, git};
use crate::op_error::OpError;
use crate::server_app::App;
use crate::worktree::reuse::admit_reuse;

pub const PREVIOUS_REF: &str = "refs/markhor/pre-refresh";
const MOVING_REF: &str = "refs/markhor/moving";

#[derive(Debug, PartialEq, Eq)]
pub enum Advance {
    Already,
    Moved,
    Left(&'static str),
}

/* clean checkouts only; reset needs prior head */
pub async fn advance(dir: &Path, target: &str, before: Option<&str>) -> Result<Advance, OpError> {
    undo_half_move(dir).await?;

    let head = commit_of(dir, "HEAD").await?;

    if head == target {
        return Ok(Advance::Already);
    }

    if !git(dir, &["status", "--porcelain"]).await?.is_empty() {
        return Ok(Advance::Left("the checkout has uncommitted changes"));
    }

    let ancestor = run(
        Tool::Git,
        dir,
        &["merge-base", "--is-ancestor", &head, target],
        READ_STEP,
    )
    .await?
    .success;

    if !ancestor && before != Some(head.as_str()) {
        return Ok(Advance::Left("the checkout has commits of its own"));
    }

    if !ancestor {
        git(dir, &["update-ref", PREVIOUS_REF, &head]).await?;
    }

    match move_head(dir, &head, target).await? {
        true => Ok(Advance::Moved),
        false => Ok(Advance::Left("the checkout changed while it was moved")),
    }
}

/* refuses local changes; false leaves tree untouched */
async fn move_head(dir: &Path, old: &str, target: &str) -> Result<bool, OpError> {
    if commit_of(dir, "HEAD").await? != old {
        return Ok(false);
    }

    git(dir, &["update-ref", MOVING_REF, target]).await?;

    let moved = swap_trees(dir, old, target).await?;

    clear_marker(dir).await?;

    Ok(moved)
}

/* any failure after files change puts the old tree back */
async fn swap_trees(dir: &Path, old: &str, target: &str) -> Result<bool, OpError> {
    let read = ["read-tree", "-m", "-u", old, target];

    match run(Tool::Git, dir, &read, PUBLISH_STEP).await {
        Ok(out) if out.success => {}
        Ok(_) => return Ok(false),
        Err(error) => {
            restore(dir, old, target).await?;

            return Err(error.into());
        }
    }

    let swap = ["update-ref", "HEAD", target, old];
    let swapped = run(Tool::Git, dir, &swap, PUBLISH_STEP).await;

    if matches!(&swapped, Ok(out) if out.success) || commit_of(dir, "HEAD").await? == target {
        return Ok(true);
    }

    restore(dir, old, target).await?;

    swapped.map(|_| false).map_err(OpError::from)
}

async fn restore(dir: &Path, old: &str, target: &str) -> Result<(), OpError> {
    let back = ["read-tree", "-m", "-u", target, old];

    crate::git::command::run_ok(Tool::Git, dir, &back, PUBLISH_STEP).await?;

    Ok(())
}

async fn clear_marker(dir: &Path) -> Result<(), OpError> {
    git(dir, &["update-ref", "-d", MOVING_REF]).await?;

    Ok(())
}

/* a cut-short move left target files under the old head */
async fn undo_half_move(dir: &Path) -> Result<(), OpError> {
    let target = match commit_of(dir, MOVING_REF).await {
        Ok(target) => target,
        Err(ToolError::Failed(_)) => return Ok(()),
        Err(other) => return Err(other.into()),
    };
    let head = commit_of(dir, "HEAD").await?;

    if head != target {
        let back = ["read-tree", "-m", "-u", &target, &head];

        if !run(Tool::Git, dir, &back, PUBLISH_STEP).await?.success {
            return Err(OpError::rejected(
                ErrorCode::GitBusy,
                "an interrupted move of this worktree needs a manual reset",
            ));
        }
    }

    clear_marker(dir).await
}

/* only free worktrees move; guard held until claim */
pub async fn advance_reused(
    app: &App,
    worktree: &Worktree,
    commit: &str,
    before: Option<&str>,
) -> Result<Option<FolderGuard>, OpError> {
    let folder = Path::new(&worktree.path);

    if worktree.state != WorktreeState::Abandoned {
        return Ok(None);
    }

    let held = admit_reuse(
        &app.worktrees,
        Some(worktree.worktree_id),
        worktree.project_id,
    )
    .await?;

    if current_branch(folder).await?.as_deref() != Some(worktree.branch.as_str()) {
        return Err(OpError::rejected(
            ErrorCode::GitBusy,
            "the worktree is on another branch than the pull request's",
        ));
    }

    match advance(folder, commit, before).await? {
        Advance::Left(reason) => Err(OpError::rejected(
            ErrorCode::GitBusy,
            format!("cannot move the worktree to the pull request head: {reason}"),
        )),
        Advance::Already | Advance::Moved => Ok(held),
    }
}

#[cfg(test)]
#[path = "pull-request-chat-advance-tests.rs"]
mod tests;
