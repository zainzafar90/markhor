use markhor_contract::ids::ProjectId;
use rusqlite::{Connection, params};

use crate::mcp::journal::record_flip;
use crate::mcp::project_tools::{ProjectTools, read_project_tools};
use crate::mcp::sessions::McpSessions;
use crate::op_error::OpError;
use crate::project::row::live_project;
use crate::store::handle::Store;

pub fn project_tools(conn: &Connection, project: ProjectId) -> Result<ProjectTools, OpError> {
    live_project(conn, project)?;

    read_project_tools(conn, project)
}

/* any flip ends every live token */
pub async fn set_tools(
    store: &Store,
    sessions: &McpSessions,
    project: ProjectId,
    next: ProjectTools,
    device: &str,
) -> Result<(), OpError> {
    let sessions = sessions.clone();
    let meta = store.meta();
    let device = device.to_owned();

    store
        .write_then(
            move |tx| {
                let before = project_tools(tx, project)?;

                tx.execute(
                    "INSERT INTO project_agent_tools (project_id, enabled, show_enabled, own_mcp_enabled)
                     VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT (project_id) DO UPDATE
                     SET enabled = excluded.enabled, show_enabled = excluded.show_enabled,
                         own_mcp_enabled = excluded.own_mcp_enabled",
                    params![project.to_string(), next.chat, next.show, next.own_mcp],
                )?;

                let flipped = before != next;

                if flipped {
                    record_flip(tx, meta, project, next, device)?;
                }

                Ok(flipped)
            },
            move |flipped| {
                if *flipped {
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

#[cfg(test)]
#[path = "mcp-project-show-tests.rs"]
mod show_tests;

#[cfg(test)]
#[path = "mcp-project-own-tests.rs"]
mod own_tests;
