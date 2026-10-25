use rusqlite::{Connection, params};
use zenro_contract::ids::{ConversationId, ProjectId};

use crate::op_error::OpError;

/* each chat keeps this many turns of files */
pub const KEEP_TURNS: usize = 200;

/* turns past the cap lose their trees; summaries stay for the diff */
pub fn drop_old_turns(
    conn: &Connection,
    chat: ConversationId,
    keep: usize,
) -> Result<usize, OpError> {
    Ok(conn.execute(
        "UPDATE checkpoints SET status = 'dropped', tree_id = NULL
         WHERE conversation_id = ?1 AND tree_id IS NOT NULL AND run_id IN (
            SELECT run_id FROM checkpoints WHERE conversation_id = ?1 AND kind = 'start'
            ORDER BY checkpoint_id DESC LIMIT -1 OFFSET ?2)",
        params![chat.to_string(), keep as i64],
    )?)
}

/* the oldest kept turns of a whole project, oldest first */
pub fn drop_oldest(conn: &Connection, project: ProjectId, turns: usize) -> Result<usize, OpError> {
    Ok(conn.execute(
        "UPDATE checkpoints SET status = 'dropped', tree_id = NULL
         WHERE tree_id IS NOT NULL AND run_id IN (
            SELECT k.run_id FROM checkpoints k
            JOIN conversations c ON c.conversation_id = k.conversation_id
            WHERE c.project_id = ?1 AND k.kind = 'start' AND k.tree_id IS NOT NULL
            ORDER BY k.checkpoint_id LIMIT ?2)",
        params![project.to_string(), turns as i64],
    )?)
}

/* every tree that must survive a sweep: kept turns, and open restores */
pub fn trees_to_keep(conn: &Connection, project: ProjectId) -> Result<Vec<String>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT k.tree_id FROM checkpoints k
         JOIN conversations c ON c.conversation_id = k.conversation_id
         WHERE c.project_id = ?1 AND k.tree_id IS NOT NULL
         UNION
         SELECT r.safety_tree FROM checkpoint_restores r
         JOIN conversations c ON c.conversation_id = r.conversation_id
         WHERE c.project_id = ?1 AND r.state IN ('started', 'done')",
    )?;

    Ok(statement
        .query_map([project.to_string()], |row| row.get(0))?
        .collect::<Result<_, _>>()?)
}

pub fn project_chats(
    conn: &Connection,
    project: ProjectId,
) -> Result<Vec<ConversationId>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT conversation_id FROM conversations WHERE project_id = ?1 ORDER BY conversation_id",
    )?;
    let ids: Vec<String> = statement
        .query_map([project.to_string()], |row| row.get(0))?
        .collect::<Result<_, _>>()?;

    ids.iter()
        .map(|id| Ok(ConversationId(crate::command::receipt::parse_uuid(id)?)))
        .collect()
}

pub fn project_path(conn: &Connection, project: ProjectId) -> Result<String, OpError> {
    Ok(conn.query_row(
        "SELECT path FROM projects WHERE project_id = ?1",
        [project.to_string()],
        |row| row.get(0),
    )?)
}

#[cfg(test)]
#[path = "checkpoint-prune-tests.rs"]
mod tests;
