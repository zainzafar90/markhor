use std::path::Path;

use markhor_contract::usage_limits::rfc3339_from_unix;
use markhor_contract::worktree::{Worktree, WorktreeKind, WorktreeStatus};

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

/* cached sizes; missing sizes trigger background measurement */
pub fn status_of(
    sizes: SizeCache,
    worktree: Worktree,
    uncommitted: Option<u32>,
    unpushed: Option<u32>,
) -> WorktreeStatus {
    let size = sizes.lookup(&worktree.path);
    let changed = sizes.changed(&worktree.path).and_then(rfc3339_from_unix);

    if size.is_none() && worktree.kind == WorktreeKind::Folder {
        sizes.request(&worktree.path);
    }

    WorktreeStatus {
        worktree,
        uncommitted,
        unpushed,
        size_bytes: size.map(|(bytes, _)| bytes),
        size_approx: size.is_some_and(|(_, approx)| approx),
        last_file_change: changed,
    }
}
