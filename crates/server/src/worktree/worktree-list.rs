use std::path::Path;

use futures::StreamExt;
use zenro_contract::ids::ProjectId;
use zenro_contract::worktree::WorktreeList;

use crate::op_error::OpError;
use crate::project::row::find_project;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::reconcile::{LIVE_IN_PROJECT, reconcile_project};
use crate::worktree::row::select_worktrees;
use crate::worktree::status::{GIT_PARALLEL, status_of};

/* with a project: reconciled first; without: as stored */
pub async fn list_worktrees(
    ctx: &WorktreeCtx,
    project_id: Option<ProjectId>,
) -> Result<WorktreeList, OpError> {
    let untracked = match project_id {
        Some(project_id) => {
            let project = ctx
                .store
                .read(move |conn| find_project(conn, project_id))
                .await?
                .ok_or_else(|| OpError::not_found("project not found"))?
                .project;

            reconcile_project(ctx, project_id, Path::new(&project.path)).await?
        }
        None => Vec::new(),
    };
    let records = ctx
        .store
        .read(move |conn| match project_id {
            Some(id) => select_worktrees(conn, LIVE_IN_PROJECT, &id.to_string()),
            None => select_worktrees(conn, "state <> ?1", "removed"),
        })
        .await?;
    let sizes = ctx.sizes.clone();
    let worktrees = futures::stream::iter(records)
        .map(|record| status_of(sizes.clone(), record))
        .buffered(GIT_PARALLEL)
        .collect()
        .await;

    Ok(WorktreeList {
        environment_id: ctx.store.meta().environment_id,
        worktrees,
        untracked,
    })
}
