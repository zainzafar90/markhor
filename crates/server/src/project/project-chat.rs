use markhor_contract::ids::{ConversationId, ProjectId};
use markhor_contract::project::ReferenceDir;
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;
use crate::project::row::load_references;

/* a chat in a project made it active */
pub fn touch_project(conn: &Connection, id: ConversationId, at: &str) -> Result<(), OpError> {
    conn.execute(
        "UPDATE projects SET last_active_at = ?2
         WHERE project_id = (SELECT project_id FROM conversations WHERE conversation_id = ?1)",
        params![id.to_string(), at],
    )?;

    Ok(())
}

/* first-turn references for a chat */
pub fn chat_references(
    conn: &Connection,
    id: ConversationId,
) -> Result<Vec<ReferenceDir>, OpError> {
    let project: Option<String> = conn
        .query_row(
            "SELECT project_id FROM conversations WHERE conversation_id = ?1",
            params![id.to_string()],
            |row| row.get(0),
        )
        .optional()?
        .flatten();

    match project {
        Some(project) => load_references(conn, ProjectId(parse_uuid(&project)?)),
        None => Ok(Vec::new()),
    }
}
