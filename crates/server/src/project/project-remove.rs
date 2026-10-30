use markhor_contract::event::Event;
use markhor_contract::ids::ProjectId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::write::OkReply;
use rusqlite::params;

use crate::journal::append::{append_project, now};
use crate::op_error::OpError;
use crate::project::row::find_project;
use crate::store::handle::Store;

/* soft: the record goes, the folder stays */
pub async fn remove_project(store: &Store, project_id: ProjectId) -> Result<OkReply, OpError> {
    let meta = store.meta();

    store
        .write(move |tx| {
            let Some(stored) = find_project(tx, project_id)? else {
                return Err(OpError::not_found("project not found"));
            };
            let reply = OkReply {
                environment_id: meta.environment_id,
            };

            if stored.removed {
                return Ok(reply);
            }

            let busy: bool = tx.query_row(
                "SELECT EXISTS (SELECT 1 FROM conversations
                                WHERE project_id = ?1 AND archived_at IS NULL)
                     OR EXISTS (SELECT 1 FROM worktrees
                                WHERE project_id = ?1 AND state <> 'removed')",
                params![project_id.to_string()],
                |row| row.get(0),
            )?;

            if busy {
                return Err(OpError::rejected(
                    ErrorCode::ProjectNotEmpty,
                    "archive the project's chats and remove its worktrees first",
                ));
            }

            let at = now(tx)?;

            tx.execute(
                "UPDATE projects SET removed_at = ?2 WHERE project_id = ?1",
                params![project_id.to_string(), at],
            )?;
            append_project(tx, meta, &at, Event::ProjectRemoved { project_id })?;

            Ok(reply)
        })
        .await
}
