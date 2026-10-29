use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, params};
use zenro_contract::ids::{ConversationId, ProjectId};
use zenro_contract::worktree::{KeepReason, Worktree, WorktreeKind};

use crate::dispatch::folder_run_active::run_active_within;
use crate::op_error::OpError;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::dependents::open_dependent;
use crate::worktree::merged::is_merged;
use crate::worktree::move_ignored::has_ignored_files;
use crate::worktree::status::{uncommitted_of, unpushed_of};
use zenro_contract::reply::ErrorCode;

/* manual skips not_merged; automatic needs it; idle needs only a clean push state */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rules {
    Manual,
    Automatic,
    Idle,
}

/* every failing check, reported together */
pub async fn keep_reasons(
    ctx: &WorktreeCtx,
    worktree: &Worktree,
    rules: Rules,
) -> Result<Vec<KeepReason>, OpError> {
    let mut reasons = Vec::new();

    if uncommitted_of(worktree).await? > 0
        || (worktree.kind == WorktreeKind::Folder
            && has_ignored_files(Path::new(&worktree.path)).await?)
    {
        reasons.push(KeepReason::UncommittedChanges);
    }

    if unpushed_of(worktree).await? > 0 {
        reasons.push(KeepReason::UnpushedCommits);
    }

    if rules == Rules::Automatic && !is_merged(worktree).await? {
        reasons.push(KeepReason::NotMerged);
    }

    reasons.extend(live_reasons(ctx, worktree).await?);

    Ok(reasons)
}

/* what no typed confirm can override */
pub async fn live_reasons(
    ctx: &WorktreeCtx,
    worktree: &Worktree,
) -> Result<Vec<KeepReason>, OpError> {
    let mut reasons = Vec::new();
    let folder = PathBuf::from(&worktree.path);
    let live = ctx.terminals.live_conversations();
    let (running, terminal, shared) = {
        let (folder, shared_with) = (folder.clone(), worktree.clone());
        let project = worktree.project_id;

        ctx.store
            .read(move |conn| {
                Ok((
                    run_active_within(conn, &folder)?
                        || scripts_within(conn, &folder)?
                        || queued_within(conn, &folder)?,
                    terminal_within(conn, &live, &folder, project)?,
                    open_dependent(conn, &shared_with)?,
                ))
            })
            .await?
    };

    if running {
        reasons.push(KeepReason::RunActive);
    }

    if terminal || ctx.terminals.live_within(&folder) {
        reasons.push(KeepReason::TerminalOpen);
    }

    if shared {
        reasons.push(KeepReason::Shared);
    }

    Ok(reasons)
}

pub(crate) fn terminal_within(
    conn: &rusqlite::Connection,
    live: &[ConversationId],
    folder: &Path,
    project: ProjectId,
) -> Result<bool, OpError> {
    for chat in live {
        let place: Option<(String, Option<String>)> = conn
            .query_row(
                "SELECT cwd, project_id FROM conversations WHERE conversation_id = ?1",
                params![chat.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;

        if place.is_some_and(|(cwd, owner)| {
            Path::new(&cwd).starts_with(folder) || owner.as_deref() == Some(&project.to_string())
        }) {
            return Ok(true);
        }
    }

    Ok(false)
}

pub async fn require_idle(ctx: &WorktreeCtx, worktree: &Worktree) -> Result<(), OpError> {
    let blockers = live_reasons(ctx, worktree).await?;

    if blockers.is_empty() {
        return Ok(());
    }

    Err(OpError::rejected(
        ErrorCode::RunActive,
        format!("the worktree is in use: {blockers:?}"),
    ))
}

pub fn scripts_within(conn: &rusqlite::Connection, folder: &Path) -> Result<bool, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT c.cwd FROM script_runs r JOIN conversations c
         ON c.conversation_id = r.conversation_id WHERE r.status = 'running'",
    )?;
    let folders = statement.query_map([], |row| row.get::<_, String>(0))?;

    for cwd in folders {
        if Path::new(&cwd?).starts_with(folder) {
            return Ok(true);
        }
    }

    Ok(false)
}

pub fn queued_within(conn: &rusqlite::Connection, folder: &Path) -> Result<bool, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT r.cwd FROM command_states s JOIN receipts r
         ON r.command_id = s.command_id WHERE s.status = 'queued'",
    )?;
    let folders = statement.query_map([], |row| row.get::<_, String>(0))?;

    for cwd in folders {
        if Path::new(&cwd?).starts_with(folder) {
            return Ok(true);
        }
    }

    Ok(false)
}

#[cfg(test)]
#[path = "worktree-guards-tests.rs"]
mod tests;
