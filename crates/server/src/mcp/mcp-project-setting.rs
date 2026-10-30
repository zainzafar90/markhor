use markhor_contract::ids::ProjectId;
use rusqlite::{Connection, OptionalExtension, params};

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

/* turning it off ends every live token of the project at once */
pub async fn set_enabled(
    store: &Store,
    sessions: &McpSessions,
    project: ProjectId,
    enabled: bool,
) -> Result<(), OpError> {
    let sessions = sessions.clone();

    store
        .write_then(
            move |tx| {
                live_project(tx, project)?;
                tx.execute(
                    "INSERT INTO project_agent_tools (project_id, enabled) VALUES (?1, ?2)
                 ON CONFLICT (project_id) DO UPDATE SET enabled = excluded.enabled",
                    params![project.to_string(), enabled],
                )?;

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
