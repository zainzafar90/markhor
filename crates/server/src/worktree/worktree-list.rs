use std::path::Path;
use std::sync::Arc;

use futures::StreamExt;
use zenro_adapter_fake::Barriers;
use zenro_contract::ids::ProjectId;
use zenro_contract::worktree::WorktreeList;

use crate::dispatch::folder_locks::FolderLocks;
use crate::op_error::OpError;
use crate::project::row::find_project;
use crate::store::handle::Store;
use crate::worktree::reconcile::{LIVE_IN_PROJECT, reconcile_project};
use crate::worktree::row::select_worktrees;
use crate::worktree::status::status_of;

const GIT_PARALLEL: usize = 8;

/* with a project: reconciled first; without: as stored */
pub async fn list_worktrees(
    store: &Store,
    barriers: &Arc<Barriers>,
    folders: &Arc<FolderLocks>,
    project_id: Option<ProjectId>,
) -> Result<WorktreeList, OpError> {
    let untracked = match project_id {
        Some(project_id) => {
            let project = store
                .read(move |conn| find_project(conn, project_id))
                .await?
                .ok_or_else(|| OpError::not_found("project not found"))?
                .project;

            reconcile_project(
                store,
                barriers,
                folders,
                project_id,
                Path::new(&project.path),
            )
            .await?
        }
        None => Vec::new(),
    };
    let records = store
        .read(move |conn| match project_id {
            Some(id) => select_worktrees(conn, LIVE_IN_PROJECT, &id.to_string()),
            None => select_worktrees(conn, "state <> ?1", "removed"),
        })
        .await?;
    let worktrees = futures::stream::iter(records)
        .map(status_of)
        .buffered(GIT_PARALLEL)
        .collect()
        .await;

    Ok(WorktreeList {
        environment_id: store.meta().environment_id,
        worktrees,
        untracked,
    })
}
