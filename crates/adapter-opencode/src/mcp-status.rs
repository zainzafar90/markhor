use std::time::Duration;

use markhor_contract::adapter::AdapterEvent;
use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use serde_json::Value;
use tokio::task::{JoinError, JoinSet};
use tokio::time::timeout;

use crate::drive::Driver;
use crate::http::Endpoint;
use crate::model_list::PROBE_LIMIT;
use crate::session_api::success_json;

const MCP_PATH: &str = "/api/mcp";

const MCP_STATUS_EVENT: &str = "mcp.status.changed";

/* GET /api/mcp: data[{name, status: {status}}]; malformed is an error */
pub fn mcp_servers(reply: &Value) -> Result<Vec<McpServerState>, String> {
    let items = reply
        .get("data")
        .and_then(Value::as_array)
        .ok_or("mcp reply has no data array")?;

    items.iter().map(mcp_server).collect()
}

fn mcp_server(item: &Value) -> Result<McpServerState, String> {
    let name = item
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .ok_or("mcp entry has no name")?;
    let status = item
        .pointer("/status/status")
        .and_then(Value::as_str)
        .ok_or("mcp entry has no status")?;

    Ok(McpServerState {
        name: name.to_owned(),
        state: McpConnection::from_agent_text(status),
    })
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
        Ok(reply) => success_json(&reply, "mcp status").and_then(|json| mcp_servers(&json)),
        Err(error) => Err(error.to_string()),
    };

    match read {
        Ok(servers) => Some(AdapterEvent::McpSnapshot(servers)),
        Err(error) => {
            tracing::debug!(%error, "opencode mcp status unknown");

            None
        }
    }
}

pub fn is_mcp_change(event: &Value) -> bool {
    event.get("type").and_then(Value::as_str) == Some(MCP_STATUS_EVENT)
}

/* at most one in flight; a trigger meanwhile queues one more */
#[derive(Default)]
pub struct McpRefresh {
    pub(crate) tasks: JoinSet<Option<AdapterEvent>>,
    again: bool,
}

impl Driver {
    pub fn trigger_mcp(&mut self) {
        if !self.mcp.tasks.is_empty() {
            self.mcp.again = true;

            return;
        }

        let endpoint = self.api.endpoint.clone();
        let directory = self.api.directory.clone();

        self.mcp.tasks.spawn(async move {
            timeout(
                PROBE_LIMIT,
                mcp_snapshot(&endpoint, &directory, PROBE_LIMIT),
            )
            .await
            .ok()
            .flatten()
        });
    }

    /* false when the consumer is gone */
    pub async fn on_mcp_done(&mut self, done: Result<Option<AdapterEvent>, JoinError>) -> bool {
        if let Ok(Some(snapshot)) = done
            && self.events.send(snapshot).await.is_err()
        {
            return false;
        }

        if std::mem::take(&mut self.mcp.again) {
            self.trigger_mcp();
        }

        true
    }
}

#[cfg(test)]
#[path = "mcp-status-tests.rs"]
mod tests;
