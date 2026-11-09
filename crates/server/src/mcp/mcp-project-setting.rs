use markhor_contract::ids::ProjectId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::mcp::journal::record_flip;
use crate::mcp::sessions::McpSessions;
use crate::op_error::OpError;
use crate::project::row::live_project;
use crate::store::handle::Store;

pub fn is_enabled(conn: &Connection, project: ProjectId) -> Result<bool, OpError> {
    live_project(conn, project)?;

    let enabled: Option<bool> = conn
        .query_row(
            "SELECT enabled FROM project_agent_tools WHERE project_id = ?1",
            [project.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    Ok(enabled.unwrap_or(false))
}

/* turning off ends every live token at once */
pub async fn set_enabled(
    store: &Store,
    sessions: &McpSessions,
    project: ProjectId,
    enabled: bool,
    device: &str,
) -> Result<(), OpError> {
    let sessions = sessions.clone();
    let meta = store.meta();
    let device = device.to_owned();

    store
        .write_then(
            move |tx| {
                let before = is_enabled(tx, project)?;

                tx.execute(
                    "INSERT INTO project_agent_tools (project_id, enabled) VALUES (?1, ?2)
                 ON CONFLICT (project_id) DO UPDATE SET enabled = excluded.enabled",
                    params![project.to_string(), enabled],
                )?;

                if before != enabled {
                    record_flip(tx, meta, project, enabled, device)?;
                }

                Ok(())
            },
            move |_| {
                if !enabled {
                    sessions.revoke_project(project);
                }
            },
        )
        .await?;

    Ok(())
}

#[cfg(test)]
#[path = "mcp-project-setting-tests.rs"]
mod tests;
