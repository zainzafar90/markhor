use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use rusqlite::params;
use zenro_adapter_fake::{Barriers, Point};
use zenro_contract::ids::WorktreeId;
use zenro_contract::worktree::{
    KeepReason, RemoveOutcome, Worktree, WorktreeKind, WorktreeRemoval, WorktreeState,
};

use crate::dispatch::folder_locks::FolderLocks;
use crate::dispatch::folder_run_active::run_active_within;
use crate::git::command::{PUBLISH_STEP, Tool, run_ok};
use crate::git::repo::{branch_exists, git};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::row::{change_state, find_worktree};
use crate::worktree::status::{is_merged, uncommitted_of, unpushed_of};

/* manual skips not_merged; automatic needs it */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rules {
    Manual,
    Automatic,
}

pub async fn remove_worktree(
    store: &Store,
    barriers: &Arc<Barriers>,
    folders: &Arc<FolderLocks>,
    worktree_id: WorktreeId,
    rules: Rules,
) -> Result<WorktreeRemoval, OpError> {
    let found = store
        .read(move |conn| {
            let worktree = find_worktree(conn, worktree_id)?;
            let project = match &worktree {
                Some(worktree) => Some(project_path(conn, worktree)?),
                None => None,
            };

            Ok(worktree.zip(project))
        })
        .await?;
    let Some((worktree, project)) = found else {
        return Err(OpError::not_found("worktree not found"));
    };
    let removed = WorktreeRemoval {
        worktree_id,
        outcome: RemoveOutcome::Removed,
    };

    if worktree.state == WorktreeState::Removed {
        return Ok(removed);
    }

    let _folder = folders
        .acquire_or_busy(&worktree.path, folder_wait(rules))
        .await?;

    if worktree.kind == WorktreeKind::Folder && !Path::new(&worktree.path).exists() {
        mark_removed(store, worktree).await?;
        prune(&project).await;

        return Ok(removed);
    }

    let reasons = keep_reasons(store, &worktree, rules).await?;

    if !reasons.is_empty() {
        return Ok(WorktreeRemoval {
            worktree_id,
            outcome: RemoveOutcome::Kept { reasons },
        });
    }

    let shared = worktree.clone();

    if store
        .read(move |conn| crate::worktree::dependents::open_dependent(conn, &shared))
        .await?
    {
        return Err(OpError::rejected(
            zenro_contract::reply::ErrorCode::GitBusy,
            "another open chat shares this worktree",
        ));
    }

    delete_from_git(&project, &worktree).await?;
    barriers.reach(Point::AfterWorktreeRemove).await;
    mark_removed(store, worktree).await?;

    Ok(removed)
}

/* list-driven cleanup never queues behind a holder */
fn folder_wait(rules: Rules) -> Duration {
    match rules {
        Rules::Manual => Duration::from_secs(30),
        Rules::Automatic => Duration::ZERO,
    }
}

/* every failing check, reported together */
async fn keep_reasons(
    store: &Store,
    worktree: &Worktree,
    rules: Rules,
) -> Result<Vec<KeepReason>, OpError> {
    let mut reasons = Vec::new();

    if uncommitted_of(worktree).await? > 0 {
        reasons.push(KeepReason::UncommittedChanges);
    }

    if unpushed_of(worktree).await? > 0 {
        reasons.push(KeepReason::UnpushedCommits);
    }

    if rules == Rules::Automatic && !is_merged(worktree).await {
        reasons.push(KeepReason::NotMerged);
    }

    let folder = PathBuf::from(&worktree.path);
    let running: bool = store
        .read(move |conn| run_active_within(conn, &folder))
        .await?;

    if running {
        reasons.push(KeepReason::RunActive);
    }

    Ok(reasons)
}

/* git refuses dirty folders too; no --force */
async fn delete_from_git(project: &Path, worktree: &Worktree) -> Result<(), OpError> {
    if worktree.kind == WorktreeKind::Folder {
        run_ok(
            Tool::Git,
            project,
            &["worktree", "remove", &worktree.path],
            PUBLISH_STEP,
        )
        .await?;
    }

    if !branch_exists(project, &worktree.branch).await? {
        return Ok(());
    }

    let deleted = git(project, &["branch", "-d", &worktree.branch]).await;

    match (deleted, worktree.kind) {
        (Ok(_), _) => Ok(()),
        (Err(error), WorktreeKind::Branch) => Err(error.into()),
        (Err(error), WorktreeKind::Folder) => {
            tracing::warn!(branch = %worktree.branch, %error, "folder removed; branch kept");

            Ok(())
        }
    }
}

pub async fn mark_removed(store: &Store, worktree: Worktree) -> Result<(), OpError> {
    let meta = store.meta();

    store
        .write(move |tx| change_state(tx, meta, &worktree, WorktreeState::Removed).map(|_| ()))
        .await
}

pub async fn prune(project: &Path) {
    if let Err(error) = git(project, &["worktree", "prune"]).await {
        tracing::warn!(project = %project.display(), %error, "git worktree prune failed");
    }
}

pub fn project_path(conn: &rusqlite::Connection, worktree: &Worktree) -> Result<PathBuf, OpError> {
    let path: String = conn.query_row(
        "SELECT path FROM projects WHERE project_id = ?1",
        params![worktree.project_id.to_string()],
        |row| row.get(0),
    )?;

    Ok(PathBuf::from(path))
}
