/* ported from T3 Code (MIT): apps/server/src/vcs/GitVcsDriverCore.ts refreshCheckedOutBranch */
use std::path::Path;
use std::time::Duration;

use markhor_contract::worktree::{Worktree, WorktreeState};

use crate::git::command::{PUBLISH_STEP, READ_STEP, Tool, run};
use crate::git::repo::{commit_of, current_branch, git};
use crate::op_error::OpError;
use crate::server_app::App;

const FOLDER_WAIT: Duration = Duration::from_secs(30);
pub const PREVIOUS_REF: &str = "refs/markhor/pre-refresh";

#[derive(Debug, PartialEq, Eq)]
pub enum Advance {
    Already,
    Moved,
    Left,
}

/* clean checkouts only; reset needs prior head */
pub async fn advance(dir: &Path, target: &str, before: Option<&str>) -> Result<Advance, OpError> {
    let head = commit_of(dir, "HEAD").await?;

    if head == target {
        return Ok(Advance::Already);
    }

    if !git(dir, &["status", "--porcelain"]).await?.is_empty() {
        return Ok(Advance::Left);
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
        return Ok(Advance::Left);
    }

    if ancestor {
        git_move(dir, &["merge", "--ff-only", target]).await?;

        return Ok(Advance::Moved);
    }

    git(dir, &["update-ref", PREVIOUS_REF, &head]).await?;
    /* reset --merge refuses racing edits */
    git_move(dir, &["reset", "--merge", target]).await?;

    Ok(Advance::Moved)
}

async fn git_move(dir: &Path, args: &[&str]) -> Result<(), OpError> {
    crate::git::command::run_ok(Tool::Git, dir, args, PUBLISH_STEP).await?;

    Ok(())
}

/* only free worktrees move */
pub async fn advance_reused(
    app: &App,
    worktree: &Worktree,
    commit: &str,
    before: Option<&str>,
) -> Result<(), OpError> {
    let folder = Path::new(&worktree.path);

    if worktree.state != WorktreeState::Abandoned
        || current_branch(folder).await?.as_deref() != Some(worktree.branch.as_str())
    {
        return Ok(());
    }

    let _held = app
        .worktrees
        .folders
        .acquire_or_busy(&worktree.path, FOLDER_WAIT)
        .await?;

    match advance(folder, commit, before).await? {
        Advance::Left => {
            tracing::warn!(pr = %worktree.worktree_id, "reused worktree left on its head")
        }
        Advance::Already | Advance::Moved => {}
    }

    Ok(())
}
