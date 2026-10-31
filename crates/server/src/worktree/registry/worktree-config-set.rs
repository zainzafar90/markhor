use std::path::Path;

use markhor_contract::ids::ProjectId;
use markhor_contract::worktree_settings::{
    ProjectEnvCopy, SetProjectEnvCopy, SetWorktreeSettings, WorktreeSettings,
};

use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::branch_name::require_ref;
use crate::worktree::config::{
    env_copy_of, load_settings, store_after_merge, store_env_copy, store_idle_days, store_prefix,
    store_root,
};
use crate::worktree::env_copy::require_copy_paths;
use crate::worktree::root::validate_root;

pub async fn read_settings(store: &Store) -> Result<WorktreeSettings, OpError> {
    let meta = store.meta();

    store.read(move |conn| load_settings(conn, meta)).await
}

/* validated first; one transaction writes every key */
pub async fn change_settings(
    store: &Store,
    home: &Path,
    body: SetWorktreeSettings,
) -> Result<WorktreeSettings, OpError> {
    if let Some(prefix) = body
        .worktree_branch_prefix
        .as_deref()
        .filter(|p| !p.is_empty())
    {
        require_ref(&format!("{prefix}x"))?;
    }

    let root = match body.worktrees_root.as_deref() {
        Some("") | None => None,
        Some(text) => Some(validate_root(text, home)?),
    };
    let meta = store.meta();

    store
        .write(move |tx| {
            if let Some(prefix) = &body.worktree_branch_prefix {
                store_prefix(tx, prefix)?;
            }

            if body.worktrees_root.is_some() {
                store_root(tx, root.as_deref().and_then(Path::to_str))?;
            }

            if let Some(on) = body.cleanup_after_merge {
                store_after_merge(tx, on)?;
            }

            if let Some(days) = body.idle_days {
                store_idle_days(tx, days)?;
            }

            load_settings(tx, meta)
        })
        .await
}

pub async fn read_env_copy(store: &Store, project: ProjectId) -> Result<ProjectEnvCopy, OpError> {
    let meta = store.meta();
    let paths = store.read(move |conn| env_copy_of(conn, project)).await?;

    Ok(ProjectEnvCopy {
        environment_id: meta.environment_id,
        project_id: project,
        paths,
    })
}

pub async fn change_env_copy(
    store: &Store,
    project: ProjectId,
    body: SetProjectEnvCopy,
) -> Result<ProjectEnvCopy, OpError> {
    require_copy_paths(&body.paths)?;

    let meta = store.meta();
    let paths = body.paths;

    store
        .write(move |tx| {
            store_env_copy(tx, project, &paths)?;

            Ok(ProjectEnvCopy {
                environment_id: meta.environment_id,
                project_id: project,
                paths,
            })
        })
        .await
}
