use std::path::Path;

use zenro_contract::worktree::{Worktree, WorktreeKind, WorktreeStatus};

use crate::git::command::ToolError;
use crate::git::repo::{current_branch, uncommitted, unpushed};
use crate::worktree::size::SizeCache;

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

/* a cached size, else a background measure for the next list */
pub async fn status_of(sizes: SizeCache, worktree: Worktree) -> WorktreeStatus {
    let uncommitted = uncommitted_of(&worktree).await.ok();
    let unpushed = unpushed_of(&worktree).await.ok();
    let size = sizes.lookup(&worktree.path);

    if size.is_none() && worktree.kind == WorktreeKind::Folder {
        sizes.request(&worktree.path);
    }

    WorktreeStatus {
        worktree,
        uncommitted,
        unpushed,
        size_bytes: size.map(|(bytes, _)| bytes),
        size_approx: size.is_some_and(|(_, approx)| approx),
    }
}
