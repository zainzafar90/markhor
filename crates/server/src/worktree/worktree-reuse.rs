use std::path::Path;

use rusqlite::{Connection, params};
use zenro_contract::ids::{ConversationId, ProjectId, WorktreeId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree::{Worktree, WorktreeFacts, WorktreeKind, WorktreeState};
use zenro_contract::worktree_reuse::{ReusableList, ReusableWorktree};

use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;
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

pub async fn list_reusable(store: &Store, project: ProjectId) -> Result<ReusableList, OpError> {
    let meta = store.meta();
    let worktrees = store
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
                .collect()
        })
        .await?;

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
