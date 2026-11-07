use std::time::Duration;

use markhor_contract::adapter::AdapterEvent;
use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use serde_json::Value;
use tokio::sync::mpsc;

use crate::drive::Driver;
use crate::http::Endpoint;
use crate::model_list::PROBE_LIMIT;
use crate::session_api::success_json;

const MCP_PATH: &str = "/api/mcp";

const MCP_STATUS_EVENT: &str = "mcp.status.changed";

/* GET /api/mcp: data[{name, status: {status}}] */
pub fn mcp_servers(reply: &Value) -> Vec<McpServerState> {
    let Some(items) = reply.get("data").and_then(Value::as_array) else {
        return Vec::new();
    };

    items
        .iter()
        .filter_map(|item| {
            let name = item.get("name")?.as_str().filter(|name| !name.is_empty())?;
            let status = item.pointer("/status/status").and_then(Value::as_str);

            Some(McpServerState {
                name: name.to_owned(),
                state: status.map_or(McpConnection::Unknown, McpConnection::from_agent_text),
            })
        })
        .collect()
}

pub async fn mcp_snapshot(
    endpoint: &Endpoint,
    directory: &str,
    limit: Duration,
) -> Option<AdapterEvent> {
    let read = match endpoint
        .call("GET", MCP_PATH, Some(directory), None, limit)
        .await
    {
        Ok(reply) => success_json(&reply, "mcp status"),
        Err(error) => Err(error.to_string()),
    };

    match read {
        Ok(reply) => Some(AdapterEvent::McpSnapshot(mcp_servers(&reply))),
        Err(error) => {
            tracing::debug!(%error, "opencode mcp status unknown");

            None
        }
    }
}

/* false when the consumer is gone */
pub async fn send_mcp(
    endpoint: &Endpoint,
    directory: &str,
    events: &mpsc::Sender<AdapterEvent>,
) -> bool {
    match mcp_snapshot(endpoint, directory, PROBE_LIMIT).await {
        Some(snapshot) => events.send(snapshot).await.is_ok(),
        None => true,
    }
}

pub fn is_mcp_change(event: &Value) -> bool {
    event.get("type").and_then(Value::as_str) == Some(MCP_STATUS_EVENT)
}

impl Driver {
    pub async fn refresh_mcp(&self) -> bool {
        send_mcp(&self.api.endpoint, &self.api.directory, &self.events).await
    }
}

#[cfg(test)]
#[path = "mcp-status-tests.rs"]
mod tests;
