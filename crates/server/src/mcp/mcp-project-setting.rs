use markhor_contract::ids::ProjectId;
use rusqlite::{Connection, params};

use crate::mcp::journal::record_flip;
use crate::mcp::project_tools::{ProjectTools, read_project_tools};
use crate::mcp::sessions::McpSessions;
use crate::op_error::OpError;
use crate::project::row::live_project;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;

pub fn project_tools(conn: &Connection, project: ProjectId) -> Result<ProjectTools, OpError> {
    live_project(conn, project)?;

    read_project_tools(conn, project)
}

/* revoked before commit; admission reads tools first */
fn flip_tools(
    tx: &Connection,
    sessions: &McpSessions,
    meta: EnvironmentMeta,
    project: ProjectId,
    next: ProjectTools,
    device: &str,
) -> Result<(), OpError> {
    let before = project_tools(tx, project)?;

    tx.execute(
        "INSERT INTO project_agent_tools (project_id, enabled, show_enabled, own_mcp_enabled)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (project_id) DO UPDATE
         SET enabled = excluded.enabled, show_enabled = excluded.show_enabled,
             own_mcp_enabled = excluded.own_mcp_enabled",
        params![project.to_string(), next.chat, next.show, next.own_mcp],
    )?;

    if before != next {
        record_flip(tx, meta, project, next, device.to_owned())?;
        sessions.revoke_project(project);
    }

    Ok(())
}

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
        .write(move |tx| flip_tools(tx, &sessions, meta, project, next, &device))
        .await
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
