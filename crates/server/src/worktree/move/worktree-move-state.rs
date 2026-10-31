use markhor_contract::ids::ConversationId;
use markhor_contract::worktree::{Worktree, WorktreeState};
use markhor_contract::worktree_edit::FolderChanged;
use rusqlite::{Connection, OptionalExtension, params};

use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;
use crate::worktree::folder::change_folder;
use crate::worktree::row::{change_state, find_worktree};

pub fn prepare(
    conn: &Connection,
    chat: ConversationId,
    worktree: &Worktree,
    cwd: &str,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO pending_worktree_moves (conversation_id, worktree_id, previous_cwd, cwd)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            chat.to_string(),
            worktree.worktree_id.to_string(),
            worktree.path,
            cwd
        ],
    )?;

    Ok(())
}

pub fn transferred(conn: &Connection, chat: ConversationId) -> Result<(), OpError> {
    conn.execute(
        "UPDATE pending_worktree_moves SET transferred = 1 WHERE conversation_id = ?1",
        params![chat.to_string()],
    )?;

    Ok(())
}

pub fn forget(conn: &Connection, chat: ConversationId) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM pending_worktree_moves WHERE conversation_id = ?1",
        params![chat.to_string()],
    )?;

    Ok(())
}

pub fn finish(
    conn: &Connection,
    meta: EnvironmentMeta,
    chat: ConversationId,
) -> Result<(), OpError> {
    let pending: Option<(String, String, String)> = conn
        .query_row(
            "SELECT worktree_id, previous_cwd, cwd FROM pending_worktree_moves
         WHERE conversation_id = ?1 AND transferred = 1",
            params![chat.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;

    let Some((id, previous_cwd, cwd)) = pending else {
        return Err(OpError::invalid(
            "the folder move has no completed transfer",
        ));
    };

    let id = markhor_contract::ids::WorktreeId(crate::command::receipt::parse_uuid(&id)?);

    let Some(worktree) = find_worktree(conn, id)? else {
        return Err(OpError::not_found("the moving worktree is missing"));
    };

    let current: String = conn.query_row(
        "SELECT cwd FROM conversations WHERE conversation_id = ?1",
        params![chat.to_string()],
        |row| row.get(0),
    )?;

    if current != previous_cwd && current != cwd {
        return Err(OpError::invalid(
            "the chat folder changed during its pending move",
        ));
    }

    change_state(conn, meta, &worktree, WorktreeState::Removed)?;

    if current != cwd {
        change_folder(
            conn,
            meta,
            chat,
            FolderChanged {
                previous_cwd,
                cwd,
                worktree_id: None,
            },
        )?;
    }

    forget(conn, chat)
}

pub fn require_settled(conn: &rusqlite::Connection, chat: ConversationId) -> Result<(), OpError> {
    let pending: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pending_worktree_moves WHERE conversation_id = ?1)",
        [chat.to_string()],
        |row| row.get(0),
    )?;

    if pending {
        return Err(OpError::rejected(
            markhor_contract::reply::ErrorCode::GitBusy,
            "a folder move is pending recovery; retry after it is reconciled",
        ));
    }

    Ok(())
}
