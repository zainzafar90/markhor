use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::ids::{ConversationId, ProjectId, WorktreeId};
use zenro_contract::write::ConversationMode;

use crate::command::receipt::{parse_harness, parse_uuid};
use crate::conversation::create::Stored;
use crate::op_error::OpError;

pub struct Existing {
    pub request_title: Option<String>,
    pub request_cwd: Option<String>,
    pub mode: ConversationMode,
    pub stored: Stored,
}

/* mode is worktree when a folder worktree was made */
pub fn find_existing(conn: &Connection, id: ConversationId) -> Result<Option<Existing>, OpError> {
    let row = conn
        .query_row(
            "SELECT c.request_title, c.request_cwd, c.title, c.cwd, c.default_model, c.harness,
                 c.project_id, c.worktree_id,
                 EXISTS (SELECT 1 FROM worktrees w WHERE w.conversation_id = c.conversation_id
                         AND w.kind = 'folder')
             FROM conversations c WHERE c.conversation_id = ?1",
            params![id.to_string()],
            |row| {
                Ok((
                    (
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ),
                    row.get::<_, String>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, bool>(8)?,
                ))
            },
        )
        .optional()?;

    let Some((texts, harness, project_id, worktree_id, folder)) = row else {
        return Ok(None);
    };
    let (request_title, request_cwd, title, cwd, default_model) = texts;
    let mode = if folder {
        ConversationMode::Worktree
    } else {
        ConversationMode::InFolder
    };

    Ok(Some(Existing {
        request_title,
        request_cwd,
        mode,
        stored: Stored {
            title,
            cwd,
            default_model,
            harness: parse_harness(&harness)?,
            project_id: project_id
                .map(|id| parse_uuid(&id).map(ProjectId))
                .transpose()?,
            worktree_id: worktree_id
                .map(|id| parse_uuid(&id).map(WorktreeId))
                .transpose()?,
        },
    }))
}
