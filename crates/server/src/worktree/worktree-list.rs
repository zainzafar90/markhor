use std::path::Path;

use markhor_contract::ids::ProjectId;
use markhor_contract::worktree::{WorktreeKind, WorktreeList};

use crate::op_error::OpError;
use crate::project::row::find_project;
use crate::worktree::config::load_config;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::reconcile::{LIVE_IN_PROJECT, untracked_folders};
use crate::worktree::row::select_worktrees;

pub async fn list_worktrees(
    ctx: &WorktreeCtx,
    project_id: Option<ProjectId>,
) -> Result<WorktreeList, OpError> {
    let records = ctx
        .store
        .read(move |conn| match project_id {
            Some(id) => select_worktrees(conn, LIVE_IN_PROJECT, &id.to_string()),
            None => select_worktrees(conn, "state <> ?1", "removed"),
        })
        .await?;
    let records: Vec<_> = records
        .into_iter()
        .filter(|row| row.kind != WorktreeKind::Folder || Path::new(&row.path).is_dir())
        .collect();
    let untracked = match project_id {
        Some(id) => {
            let (project, config) = ctx
                .store
                .read(move |conn| {
                    let project = find_project(conn, id)?
                        .ok_or_else(|| OpError::not_found("project not found"))?
                        .project;

                    Ok((project, load_config(conn)?))
                })
                .await?;

            untracked_folders(id, Path::new(&project.path), &config, &records).await
        }
        None => Vec::new(),
    };
    let worktrees = ctx.statuses.snapshot(records, &ctx.sizes);

    Ok(WorktreeList {
        environment_id: ctx.store.meta().environment_id,
        worktrees,
        untracked,
    })
}
