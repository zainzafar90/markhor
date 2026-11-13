use markhor_contract::event::{Event, EventEnvelope};
use markhor_contract::ids::{ConversationId, ProjectId, Seq};
use rusqlite::{Connection, params};

use crate::op_error::OpError;
use crate::project::chat::touch_project;
use crate::project::row::{insert_project, update_project};
use crate::usage::limits_record::store_limits;
use crate::worktree::folder::{store_divider, store_folder};
use crate::worktree::row::{insert_worktree, store_pr, store_state};

/* projects, references, worktrees and archive state */
pub const WORKSPACE_RESET: &str = "
UPDATE conversations SET project_id = NULL, worktree_id = NULL, archived_at = NULL;
DELETE FROM worktrees;
DELETE FROM project_references;
DELETE FROM projects;
";

/* project.* and limits: null conversation_id */
pub fn replay_project(conn: &Connection, envelope: EventEnvelope) -> Result<(), OpError> {
    let at = envelope.at;

    match envelope.event {
        Event::ProjectCreated(created) => insert_project(conn, &created, &at),
        Event::ProjectUpdated(facts) => update_project(conn, &facts),
        Event::ProjectRemoved { project_id } => {
            conn.execute(
                "UPDATE projects SET removed_at = ?2 WHERE project_id = ?1",
                params![project_id.to_string(), at],
            )?;

            Ok(())
        }
        Event::UsageLimitsObserved(limits) => store_limits(conn, &limits),
        Event::PrUpdated(_) | Event::ProjectAgentToolsChanged(_) => Ok(()),
        _ => Err(OpError::Persistence(format!(
            "event {} names no conversation",
            envelope.seq
        ))),
    }
}

pub fn replay_chat_workspace(
    conn: &Connection,
    conversation: ConversationId,
    at: &str,
    seq: Seq,
    event: Event,
) -> Result<(), OpError> {
    match event {
        Event::ConversationArchived {} => set_archived(conn, conversation, Some(at)),
        Event::ConversationUnarchived {} => set_archived(conn, conversation, None),
        Event::WorktreeCreated(facts) => insert_worktree(conn, conversation, &facts, at),
        Event::WorktreeStateChanged(change) => store_state(conn, change.worktree_id, change.state),
        Event::WorktreePublished(published) => store_pr(
            conn,
            published.worktree_id,
            published.pr_url.as_deref(),
            published.pr_number,
        ),
        Event::ConversationFolderChanged(change) => {
            store_folder(conn, conversation, &change.cwd, change.worktree_id)?;

            store_divider(conn, conversation, seq, &change)
        }
        _ => Err(OpError::Persistence(
            "not a chat workspace event".to_owned(),
        )),
    }
}

/* as create: chat joins and bumps its project */
pub fn join_project(
    conn: &Connection,
    conversation: ConversationId,
    project_id: Option<ProjectId>,
    at: &str,
) -> Result<(), OpError> {
    let Some(project_id) = project_id else {
        return Ok(());
    };

    conn.execute(
        "UPDATE conversations SET project_id = ?2 WHERE conversation_id = ?1",
        params![conversation.to_string(), project_id.to_string()],
    )?;

    touch_project(conn, conversation, at)
}

fn set_archived(
    conn: &Connection,
    conversation: ConversationId,
    at: Option<&str>,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET archived_at = ?2 WHERE conversation_id = ?1",
        params![conversation.to_string(), at],
    )?;

    Ok(())
}
