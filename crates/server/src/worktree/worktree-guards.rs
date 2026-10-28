use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, params};
use zenro_contract::ids::ConversationId;
use zenro_contract::worktree::{KeepReason, Worktree};

use crate::dispatch::folder_run_active::run_active_within;
use crate::op_error::OpError;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::dependents::open_dependent;
use crate::worktree::merged::is_merged;
use crate::worktree::status::{uncommitted_of, unpushed_of};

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

    if uncommitted_of(worktree).await? > 0 {
        reasons.push(KeepReason::UncommittedChanges);
    }

    if unpushed_of(worktree).await? > 0 {
        reasons.push(KeepReason::UnpushedCommits);
    }

    if rules == Rules::Automatic && !is_merged(worktree).await {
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

        ctx.store
            .read(move |conn| {
                Ok((
                    run_active_within(conn, &folder)?,
                    terminal_within(conn, &live, &folder)?,
                    open_dependent(conn, &shared_with)?,
                ))
            })
            .await?
    };

    if running {
        reasons.push(KeepReason::RunActive);
    }

    if terminal {
        reasons.push(KeepReason::TerminalOpen);
    }

    if shared {
        reasons.push(KeepReason::Shared);
    }

    Ok(reasons)
}

fn terminal_within(
    conn: &rusqlite::Connection,
    live: &[ConversationId],
    folder: &Path,
) -> Result<bool, OpError> {
    for chat in live {
        let cwd: Option<String> = conn
            .query_row(
                "SELECT cwd FROM conversations WHERE conversation_id = ?1",
                params![chat.to_string()],
                |row| row.get(0),
            )
            .optional()?;

        if cwd.is_some_and(|cwd| Path::new(&cwd).starts_with(folder)) {
            return Ok(true);
        }
    }

    Ok(false)
}
