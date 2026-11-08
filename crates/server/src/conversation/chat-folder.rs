use markhor_contract::ids::{ConversationId, ProjectId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

/* where a chat's agent, scripts and files live */
pub struct ChatFolder {
    pub cwd: String,
    pub project: Option<(ProjectId, String)>,
}

pub fn chat_folder(conn: &Connection, id: ConversationId) -> Result<ChatFolder, OpError> {
    let row: Option<(String, Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT c.cwd, p.project_id, p.path FROM conversations c
             LEFT JOIN projects p ON p.project_id = c.project_id
             WHERE c.conversation_id = ?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;

    let Some((cwd, project_id, path)) = row else {
        return Err(OpError::not_found("conversation not found"));
    };
    let project = match (project_id, path) {
        (Some(project_id), Some(path)) => Some((ProjectId(parse_uuid(&project_id)?), path)),
        _ => None,
    };

    Ok(ChatFolder { cwd, project })
}

/* files must not read a folder mid-move */
pub fn settled_folder(conn: &Connection, id: ConversationId) -> Result<ChatFolder, OpError> {
    crate::worktree::move_state::require_settled(conn, id)?;

    chat_folder(conn, id)
}
