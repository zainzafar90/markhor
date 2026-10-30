use futures::StreamExt;
use markhor_contract::worktree::WorktreeStatus;

use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::status::{GIT_PARALLEL, uncommitted_of, unpushed_of};

pub async fn complete_statuses(
    ctx: &WorktreeCtx,
    statuses: Vec<WorktreeStatus>,
) -> Vec<WorktreeStatus> {
    futures::stream::iter(statuses)
        .map(|mut status| async move {
            let _permit = ctx.statuses.jobs.acquire().await;
            let dirty = uncommitted_of(&status.worktree).await;
            let ahead = unpushed_of(&status.worktree).await;

            status.uncommitted = dirty.ok();
            status.unpushed = ahead.ok();

            status
        })
        .buffered(GIT_PARALLEL)
        .collect()
        .await
}

#[cfg(test)]
#[path = "worktree-legacy-status-tests.rs"]
mod tests;
