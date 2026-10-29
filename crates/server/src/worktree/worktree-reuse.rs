use std::path::Path;

use rusqlite::{Connection, params};
use zenro_contract::ids::{ConversationId, ProjectId, WorktreeId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree::{Worktree, WorktreeFacts, WorktreeKind, WorktreeState};
use zenro_contract::worktree_reuse::{ReusableList, ReusableWorktree};

use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::dependents::open_dependent;
use crate::worktree::replace::replace_worktree;
use crate::worktree::row::{find_worktree, select_worktrees};

/* kept after archive, folder still there, no open chat inside */
fn reusable(conn: &Connection, project: ProjectId) -> Result<Vec<Worktree>, OpError> {
    let kept = select_worktrees(
        conn,
        "project_id = ?1 AND state = 'abandoned' AND kind = 'folder'",
        &project.to_string(),
    )?;
    let mut free = Vec::new();

    for worktree in kept {
        if Path::new(&worktree.path).is_dir() && !open_dependent(conn, &worktree)? {
            free.push(worktree);
        }
    }

    Ok(free)
}

pub async fn list_reusable(ctx: &WorktreeCtx, project: ProjectId) -> Result<ReusableList, OpError> {
    let meta = ctx.store.meta();
    let candidates = ctx
        .store
        .read(move |conn| {
            reusable(conn, project)?
                .into_iter()
                .map(|worktree| {
                    let title: String = conn.query_row(
                        "SELECT title FROM conversations WHERE conversation_id = ?1",
                        params![worktree.conversation_id.to_string()],
                        |row| row.get(0),
                    )?;

                    Ok(ReusableWorktree {
                        worktree_id: worktree.worktree_id,
                        branch: worktree.branch,
                        base_branch: worktree.base_branch,
                        path: worktree.path,
                        title,
                    })
                })
                .collect::<Result<Vec<_>, OpError>>()
        })
        .await?;

    let mut worktrees = Vec::new();

    for worktree in candidates {
        match admit_candidate(
            ctx,
            worktree.worktree_id,
            project,
            std::time::Duration::ZERO,
        )
        .await
        {
            Ok(_guard) => worktrees.push(worktree),
            Err(OpError::Rejected {
                code: ErrorCode::GitBusy | ErrorCode::NotFound,
                ..
            }) => {}
            Err(error) => return Err(error),
        }
    }

    Ok(ReusableList {
        environment_id: meta.environment_id,
        worktrees,
    })
}

/* before the new chat exists, or its own folder would read as a second user */
pub fn require_free(
    tx: &Connection,
    id: WorktreeId,
    project: ProjectId,
) -> Result<Worktree, OpError> {
    let Some(old) = find_worktree(tx, id)?.filter(|old| old.project_id == project) else {
        return Err(OpError::not_found("worktree not found"));
    };

    if old.kind != WorktreeKind::Folder || old.state == WorktreeState::Removed {
        return Err(OpError::not_found("worktree not found"));
    }

    let free = reusable(tx, project)?
        .iter()
        .any(|worktree| worktree.worktree_id == id);

    match free {
        true => Ok(old),
        false => Err(OpError::rejected(
            ErrorCode::GitBusy,
            "that worktree is in use by another chat",
        )),
    }
}

/* the new chat takes over the folder; never commits */
pub fn claim_worktree(
    tx: &Connection,
    meta: EnvironmentMeta,
    old: &Worktree,
    chat: ConversationId,
) -> Result<WorktreeFacts, OpError> {
    replace_worktree(tx, meta, old, chat, &old.branch)
}

pub async fn admit_reuse(
    ctx: &crate::worktree::ctx::WorktreeCtx,
    id: Option<WorktreeId>,
    project: ProjectId,
) -> Result<Option<crate::dispatch::folder_locks::FolderGuard>, OpError> {
    let Some(id) = id else {
        return Ok(None);
    };
    admit_candidate(ctx, id, project, std::time::Duration::from_secs(30))
        .await
        .map(Some)
}

async fn admit_candidate(
    ctx: &WorktreeCtx,
    id: WorktreeId,
    project: ProjectId,
    wait: std::time::Duration,
) -> Result<crate::dispatch::folder_locks::FolderGuard, OpError> {
    let old = ctx
        .store
        .read(move |conn| require_free(conn, id, project))
        .await?;
    let guard = ctx.folders.acquire_or_busy(&old.path, wait).await?;
    let old = ctx
        .store
        .read(move |conn| require_free(conn, id, project))
        .await?;

    if crate::worktree::status::uncommitted_of(&old).await? > 0
        || crate::worktree::merged::is_merged(&old).await?
        || !crate::worktree::guards::live_reasons(ctx, &old)
            .await?
            .is_empty()
    {
        return Err(OpError::rejected(
            ErrorCode::GitBusy,
            "the worktree is dirty, merged, or in use",
        ));
    }

    Ok(guard)
}
