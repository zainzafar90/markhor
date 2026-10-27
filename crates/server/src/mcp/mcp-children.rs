use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::agent_controls::PermissionMode;
use zenro_contract::ids::ConversationId;

use crate::command::receipt::parse_uuid;
use crate::conversation::controls::parse_mode;
use crate::mcp::child_mode::breach;
use crate::op_error::OpError;

pub const MAX_LIVE_CHILDREN: u32 = 4;
pub const MAX_CHILDREN_PER_DAY: u32 = 12;
pub const MAX_LIVE_CHILDREN_PER_SERVER: u32 = 16;
pub const MAX_TASKS_PER_DAY: u32 = 5;

const DAY_SECONDS: i64 = 86_400;

/* a chat with work queued or running; an archived one is done */
const LIVE_CHILD: &str = "c.archived_at IS NULL AND EXISTS (
    SELECT 1 FROM command_states s WHERE s.conversation_id = c.conversation_id
    AND s.status IN ('queued', 'dispatching', 'running'))";

/* the chat whose agent started this one */
pub fn started_by(
    conn: &Connection,
    chat: ConversationId,
) -> Result<Option<ConversationId>, OpError> {
    let parent: Option<String> = conn
        .query_row(
            "SELECT parent_conversation_id FROM agent_creations
             WHERE result_id = ?1 AND kind = 'chat'",
            [chat.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    parent
        .map(|id| parse_uuid(&id).map(ConversationId))
        .transpose()
}

/* a stranger's chat and a missing one read the same */
pub fn require_own_child(
    conn: &Connection,
    parent: ConversationId,
    child: ConversationId,
) -> Result<(), OpError> {
    match started_by(conn, child)? {
        Some(owner) if owner == parent => Ok(()),
        _ => Err(OpError::not_found("that is not a chat you started")),
    }
}

/* the live ceiling, read in the same transaction that accepts the message */
pub fn require_within_ceiling(
    conn: &Connection,
    parent: ConversationId,
    child: ConversationId,
) -> Result<(), OpError> {
    match ceiling_breach(conn, parent, child, None)? {
        Some(reason) => Err(OpError::invalid(reason)),
        None => Ok(()),
    }
}

/* the mode a claimed turn will launch with must fit the parent's mode as it is now */
pub fn queued_breach(
    conn: &Connection,
    chat: ConversationId,
    launching: PermissionMode,
) -> Result<Option<String>, OpError> {
    match started_by(conn, chat)? {
        Some(parent) => ceiling_breach(conn, parent, chat, Some(launching)),
        None => Ok(None),
    }
}

/* `launching`: the child's mode when it is already fixed, else the stored one */
fn ceiling_breach(
    conn: &Connection,
    parent: ConversationId,
    child: ConversationId,
    launching: Option<PermissionMode>,
) -> Result<Option<String>, OpError> {
    let mode_of = |chat: ConversationId| -> Result<PermissionMode, OpError> {
        let text: String = conn.query_row(
            "SELECT permission_mode FROM conversations WHERE conversation_id = ?1",
            [chat.to_string()],
            |row| row.get(0),
        )?;

        parse_mode(&text)
    };
    let own_folder: Option<String> = conn.query_row(
        "SELECT worktree_id FROM conversations WHERE conversation_id = ?1",
        [child.to_string()],
        |row| row.get(0),
    )?;

    let child_mode = match launching {
        Some(mode) => mode,
        None => mode_of(child)?,
    };

    Ok(breach(mode_of(parent)?, child_mode, own_folder.is_none()))
}

pub fn live_children(conn: &Connection, parent: ConversationId) -> Result<u32, OpError> {
    let count = conn.query_row(
        &format!(
            "SELECT COUNT(*) FROM agent_creations a
             JOIN conversations c ON c.conversation_id = a.result_id
             WHERE a.parent_conversation_id = ?1 AND a.kind = 'chat' AND {LIVE_CHILD}"
        ),
        [parent.to_string()],
        |row| row.get(0),
    )?;

    Ok(count)
}

pub fn live_children_on_server(conn: &Connection) -> Result<u32, OpError> {
    let count = conn.query_row(
        &format!(
            "SELECT COUNT(*) FROM agent_creations a
             JOIN conversations c ON c.conversation_id = a.result_id
             WHERE a.kind = 'chat' AND {LIVE_CHILD}"
        ),
        [],
        |row| row.get(0),
    )?;

    Ok(count)
}

/* kind is 'chat' or 'task' */
pub fn made_today(
    conn: &Connection,
    parent: ConversationId,
    kind: &str,
    now: i64,
) -> Result<u32, OpError> {
    let count = conn.query_row(
        "SELECT COUNT(*) FROM agent_creations
         WHERE parent_conversation_id = ?1 AND kind = ?2 AND created_at > ?3",
        params![parent.to_string(), kind, now - DAY_SECONDS],
        |row| row.get(0),
    )?;

    Ok(count)
}

pub fn record_creation(
    conn: &Connection,
    result: &str,
    parent: ConversationId,
    kind: &str,
    now: i64,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT OR IGNORE INTO agent_creations (result_id, parent_conversation_id, kind, created_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![result, parent.to_string(), kind, now],
    )?;

    Ok(())
}

#[cfg(test)]
#[path = "mcp-children-tests.rs"]
mod tests;
