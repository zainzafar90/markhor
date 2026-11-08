/* ported from T3 Code (MIT): apps/server/src/vcs/GitVcsDriverCore.ts refreshCheckedOutBranch */
use std::path::Path;

use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree::{Worktree, WorktreeState};

use crate::dispatch::folder_locks::FolderGuard;
use crate::git::command::{PUBLISH_STEP, READ_STEP, Tool, run};
use crate::git::repo::{commit_of, current_branch, git};
use crate::op_error::OpError;
use crate::server_app::App;
use crate::worktree::reuse::admit_reuse;

pub const PREVIOUS_REF: &str = "refs/markhor/pre-refresh";

#[derive(Debug, PartialEq, Eq)]
pub enum Advance {
    Already,
    Moved,
    Left(&'static str),
}

/* clean checkouts only; reset needs prior head */
pub async fn advance(dir: &Path, target: &str, before: Option<&str>) -> Result<Advance, OpError> {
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

/* refuses any local change; false leaves everything as found */
async fn move_head(dir: &Path, old: &str, target: &str) -> Result<bool, OpError> {
    if commit_of(dir, "HEAD").await? != old {
        return Ok(false);
    }

    let read = ["read-tree", "-m", "-u", old, target];

    if !run(Tool::Git, dir, &read, PUBLISH_STEP).await?.success {
        return Ok(false);
    }

    let swap = ["update-ref", "HEAD", target, old];

    if run(Tool::Git, dir, &swap, PUBLISH_STEP).await?.success {
        return Ok(true);
    }

    let back = ["read-tree", "-m", "-u", target, old];

    crate::git::command::run_ok(Tool::Git, dir, &back, PUBLISH_STEP).await?;

    Ok(false)
}

/* only free worktrees move; guard holds the folder until claimed */
pub async fn advance_reused(
    app: &App,
    worktree: &Worktree,
    commit: &str,
    before: Option<&str>,
) -> Result<Option<FolderGuard>, OpError> {
    let folder = Path::new(&worktree.path);

    if worktree.state != WorktreeState::Abandoned
        || current_branch(folder).await?.as_deref() != Some(worktree.branch.as_str())
    {
        return Ok(None);
    }

    let held = admit_reuse(
        &app.worktrees,
        Some(worktree.worktree_id),
        worktree.project_id,
    )
    .await?;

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
