use std::collections::HashSet;

use markhor_contract::ids::ConversationId;
use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* one row per report; reports are rare */
pub const MCP_STATES_SQL: &str = "
SELECT json_extract(envelope, '$.data') FROM journal
WHERE type = 'run.mcp_server' AND conversation_id = ?1
ORDER BY seq DESC LIMIT 200
";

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

pub fn chat_mcp_servers(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Vec<McpServerState>, OpError> {
    let mut statement = conn.prepare_cached(MCP_STATES_SQL)?;
    let rows = statement.query_map(params![conversation_id.to_string()], |row| {
        row.get::<_, String>(0)
    })?;
    let mut reports = Vec::new();

    for row in rows {
        reports.push(serde_json::from_str(&row?)?);
    }

    Ok(newest_per_server(reports))
}

#[cfg(test)]
#[path = "chat-mcp-tests.rs"]
mod tests;
