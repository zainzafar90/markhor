use std::path::Path;

use zenro_contract::worktree::{Worktree, WorktreeKind, WorktreeStatus};

use crate::git::command::{READ_STEP, Tool, ToolError, run};
use crate::git::repo::{current_branch, merged_into_base, uncommitted, unpushed};

/* git reads in flight at once */
pub const GIT_PARALLEL: usize = 8;

/* branch records own changes only while checked out */
pub async fn uncommitted_of(worktree: &Worktree) -> Result<u32, ToolError> {
    let dir = Path::new(&worktree.path);

    if worktree.kind == WorktreeKind::Branch
        && current_branch(dir).await?.as_deref() != Some(worktree.branch.as_str())
    {
        return Ok(0);
    }

    uncommitted(dir).await
}

pub async fn unpushed_of(worktree: &Worktree) -> Result<u32, ToolError> {
    unpushed(
        Path::new(&worktree.path),
        &worktree.branch,
        &worktree.base_branch,
    )
    .await
}

pub async fn status_of(worktree: Worktree) -> WorktreeStatus {
    let uncommitted = uncommitted_of(&worktree).await.ok();
    let unpushed = unpushed_of(&worktree).await.ok();

    WorktreeStatus {
        worktree,
        uncommitted,
        unpushed,
        size_bytes: None,
    }
}

/* merged into base, or its PR merged */
pub async fn is_merged(worktree: &Worktree) -> bool {
    let dir = Path::new(&worktree.path);
    let local = merged_into_base(
        dir,
        &worktree.branch,
        &worktree.base_branch,
        &worktree.base_commit,
    )
    .await;

    if matches!(local, Ok(true)) {
        return true;
    }

    let Some(number) = worktree.pr_number else {
        return false;
    };
    let number = number.to_string();
    let args = ["pr", "view", &number, "--json", "state", "--jq", ".state"];

    match run(Tool::Gh, dir, &args, READ_STEP).await {
        Ok(output) => output.success && output.stdout.trim() == "MERGED",
        Err(error) => {
            tracing::info!(%error, "could not ask gh whether the PR merged");

            false
        }
    }
}
