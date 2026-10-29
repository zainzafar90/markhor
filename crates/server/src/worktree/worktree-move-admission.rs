use std::path::Path;

use rusqlite::params;
use zenro_contract::ids::{ConversationId, ProjectId};
use zenro_contract::reply::ErrorCode;

use crate::conversation::folder::chat_folder;
use crate::dispatch::folder_run_active::run_active_within;
use crate::op_error::OpError;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::guards::{queued_within, scripts_within, terminal_within};

pub async fn require_checkout_idle(
    ctx: &WorktreeCtx,
    chat: ConversationId,
    project: ProjectId,
    cwd: &str,
) -> Result<bool, OpError> {
    let cwd = cwd.to_owned();
    let terminals = ctx.terminals.live_conversations();
    let terminal_inside = ctx.terminals.live_within(Path::new(&cwd));

    ctx.store
        .read(move |conn| {
            if chat_folder(conn, chat)?.cwd != cwd {
                return Err(OpError::rejected(
                    ErrorCode::GitBusy,
                    "the chat folder changed; retry",
                ));
            }

            let folder = Path::new(&cwd);

            if run_active_within(conn, folder)?
                || scripts_within(conn, folder)?
                || queued_within(conn, folder)?
                || terminal_inside
                || terminal_within(conn, &terminals, folder, project)?
            {
                return Err(OpError::rejected(
                    ErrorCode::RunActive,
                    "an agent, script or project terminal is active",
                ));
            }

            shares_checkout(conn, chat, &cwd)
        })
        .await
}

pub async fn require_project_idle(
    ctx: &WorktreeCtx,
    project: ProjectId,
    cwd: &str,
) -> Result<(), OpError> {
    let cwd = cwd.to_owned();
    let terminals = ctx.terminals.live_conversations();
    let terminal_inside = ctx.terminals.live_within(Path::new(&cwd));

    ctx.store
        .read(move |conn| {
            let folder = Path::new(&cwd);

            if run_active_within(conn, folder)?
                || scripts_within(conn, folder)?
                || queued_within(conn, folder)?
                || terminal_inside
                || terminal_within(conn, &terminals, folder, project)?
            {
                return Err(OpError::rejected(
                    ErrorCode::RunActive,
                    "an agent, script or project terminal is active",
                ));
            }

            Ok(())
        })
        .await
}

/* other open chats using this very checkout */
pub fn shares_checkout(
    conn: &rusqlite::Connection,
    chat: ConversationId,
    project: &str,
) -> Result<bool, OpError> {
    let others: i64 = conn.query_row(
        "SELECT COUNT(*) FROM conversations
         WHERE cwd = ?2 AND conversation_id <> ?1 AND archived_at IS NULL",
        params![chat.to_string(), project],
        |row| row.get(0),
    )?;

    Ok(others > 0)
}
