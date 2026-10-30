use std::path::{Path, PathBuf};
use std::time::Duration;

use markhor_adapter_fake::Point;
use markhor_contract::ids::WorktreeId;
use markhor_contract::worktree::{
    KeepReason, RemoveOutcome, Worktree, WorktreeKind, WorktreeRemoval, WorktreeState,
};
use rusqlite::params;

use crate::git::command::{PUBLISH_STEP, Tool, run_ok};
use crate::git::repo::{branch_exists, git};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::config::load_config;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::guards::{Rules, keep_reasons};
use crate::worktree::root::{managed_roots, require_managed};
use crate::worktree::row::{change_state, find_worktree};

/* record, project folder, and managed roots */
pub struct Found {
    pub worktree: Worktree,
    pub project: PathBuf,
    pub roots: Vec<PathBuf>,
}

pub async fn find_for_removal(
    ctx: &WorktreeCtx,
    worktree_id: WorktreeId,
) -> Result<Found, OpError> {
    let found = ctx
        .store
        .read(move |conn| {
            let Some(worktree) = find_worktree(conn, worktree_id)? else {
                return Ok(None);
            };
            let project = project_path(conn, &worktree)?;
            let roots = managed_roots(&project, &load_config(conn)?);

            Ok(Some(Found {
                worktree,
                project,
                roots,
            }))
        })
        .await?;

    found.ok_or_else(|| OpError::not_found("worktree not found"))
}

pub async fn remove_worktree(
    ctx: &WorktreeCtx,
    worktree_id: WorktreeId,
    rules: Rules,
) -> Result<WorktreeRemoval, OpError> {
    let Found { worktree, .. } = find_for_removal(ctx, worktree_id).await?;
    let removed = WorktreeRemoval {
        worktree_id,
        outcome: RemoveOutcome::Removed,
    };

    if worktree.state == WorktreeState::Removed {
        return Ok(removed);
    }

    let _folder = ctx
        .folders
        .acquire_or_busy(&worktree.path, folder_wait(rules))
        .await?;

    remove_locked(ctx, worktree_id, rules).await
}

/* caller holds the folder lock */
pub(super) async fn remove_locked(
    ctx: &WorktreeCtx,
    worktree_id: WorktreeId,
    rules: Rules,
) -> Result<WorktreeRemoval, OpError> {
    let removed = WorktreeRemoval {
        worktree_id,
        outcome: RemoveOutcome::Removed,
    };
    let Found {
        worktree,
        project,
        roots,
    } = find_for_removal(ctx, worktree_id).await?;

    if worktree.state == WorktreeState::Removed {
        return Ok(removed);
    }

    let owner = worktree.conversation_id;
    let archived = ctx
        .store
        .read(move |conn| {
            crate::conversation::archive::archived_at(conn, owner).map(|at| at.is_some())
        })
        .await?;

    if rules != Rules::Manual && !archived {
        return Ok(WorktreeRemoval {
            worktree_id,
            outcome: RemoveOutcome::Kept {
                reasons: vec![KeepReason::Shared],
            },
        });
    }

    if worktree.kind == WorktreeKind::Folder && !Path::new(&worktree.path).exists() {
        mark_removed(&ctx.store, worktree).await?;
        prune(&project).await;

        return Ok(removed);
    }

    if worktree.kind == WorktreeKind::Folder {
        require_managed(Path::new(&worktree.path), &roots)?;
    }

    let reasons = keep_reasons(ctx, &worktree, rules).await?;

    if !reasons.is_empty() {
        return Ok(WorktreeRemoval {
            worktree_id,
            outcome: RemoveOutcome::Kept { reasons },
        });
    }

    delete_from_git(&project, &worktree).await?;
    ctx.barriers.reach(Point::AfterWorktreeRemove).await;
    mark_removed(&ctx.store, worktree).await?;

    Ok(removed)
}

/* list-driven cleanup never queues behind a holder */
fn folder_wait(rules: Rules) -> Duration {
    match rules {
        Rules::Manual => Duration::from_secs(30),
        Rules::Automatic | Rules::Idle => Duration::ZERO,
    }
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
