use std::collections::HashSet;

use markhor_contract::ids::ConversationId;
use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* no run row: unknown harness */
pub const MCP_STATES_SQL: &str = "
SELECT json_extract(j.envelope, '$.data'), d.harness FROM journal j
LEFT JOIN run_dispatches d ON d.run_id = j.run_id
WHERE j.type = 'run.mcp_server' AND j.conversation_id = ?1
ORDER BY j.seq DESC LIMIT 200
";

/* a report and the harness that sent it */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reported {
    pub server: McpServerState,
    pub harness: Option<String>,
}

/* input is newest first; removed servers drop out */
pub fn newest_per_server(reports: Vec<McpServerState>) -> Vec<McpServerState> {
    let mut seen = HashSet::new();
    let mut servers: Vec<McpServerState> = reports
        .into_iter()
        .filter(|report| seen.insert(report.name.clone()))
        .filter(|report| report.state != McpConnection::Removed)
        .collect();

    servers.sort_by(|left, right| left.name.cmp(&right.name));

    servers
}

/* snapshots remove only their own harness */
pub fn reported_by(reports: Vec<Reported>, harness: Option<&str>) -> Vec<McpServerState> {
    live_reports(reports)
        .into_iter()
        .filter(|report| report.harness.is_none() || report.harness.as_deref() == harness)
        .map(|report| report.server)
        .collect()
}

/* folds per harness, then one newest row per name */
pub fn display_servers(reports: Vec<Reported>) -> Vec<McpServerState> {
    let live = live_reports(reports);

    newest_per_server(live.into_iter().map(|report| report.server).collect())
}

/* newest first in and out; one report per (harness, name), removed pairs dropped */
fn live_reports(reports: Vec<Reported>) -> Vec<Reported> {
    let mut seen = HashSet::new();

    reports
        .into_iter()
        .filter(|report| seen.insert((report.harness.clone(), report.server.name.clone())))
        .filter(|report| report.server.state != McpConnection::Removed)
        .collect()
}

/* snapshot plus removals for omitted servers */
pub fn snapshot_reports(
    known: Vec<McpServerState>,
    snapshot: Vec<McpServerState>,
) -> Vec<McpServerState> {
    let kept: HashSet<String> = snapshot.iter().map(|server| server.name.clone()).collect();
    let gone = known
        .into_iter()
        .filter(|server| !kept.contains(&server.name))
        .map(|server| McpServerState {
            name: server.name,
            state: McpConnection::Removed,
        });

    snapshot.into_iter().chain(gone).collect()
}

pub fn chat_mcp_reports(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Vec<Reported>, OpError> {
    let mut statement = conn.prepare_cached(MCP_STATES_SQL)?;
    let rows = statement.query_map(params![conversation_id.to_string()], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
    })?;
    let mut reports = Vec::new();

    for row in rows {
        let (data, harness) = row?;

        reports.push(Reported {
            server: serde_json::from_str(&data)?,
            harness,
        });
    }

    Ok(reports)
}

pub fn chat_mcp_servers(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Vec<McpServerState>, OpError> {
    let reports = chat_mcp_reports(conn, conversation_id)?;

    Ok(display_servers(reports))
}

#[cfg(test)]
#[path = "chat-mcp-tests.rs"]
mod tests;
