use markhor_contract::adapter::AdapterEvent;
use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use serde_json::{Value, json};

use crate::drive::{Driver, Outcome};
use crate::rpc_error::RpcError;
use crate::wire::{request_line, text_at};

pub const MCP_LIST_ID: u64 = 8;

pub fn mcp_list_line(thread: &str) -> String {
    let params = json!({ "detail": "toolsAndAuthOnly", "threadId": thread });

    request_line(MCP_LIST_ID, "mcpServerStatus/list", params)
}

/* runtime state wins over auth */
fn connection(server: &Value) -> Option<McpConnection> {
    match text_at(server, "/runtimeStatus") {
        "connected" => Some(McpConnection::Connected),
        "starting" => Some(McpConnection::Pending),
        "failed" | "cancelled" => Some(McpConnection::Failed),
        "disabled" => Some(McpConnection::Disabled),
        "authenticationRequired" => Some(McpConnection::NeedsAuth),
        _ if text_at(server, "/authStatus") == "notLoggedIn" => Some(McpConnection::NeedsAuth),
        _ => None,
    }
}

pub fn mcp_list_events(result: &Value) -> Vec<AdapterEvent> {
    let Some(servers) = result.get("data").and_then(Value::as_array) else {
        return Vec::new();
    };

    servers
        .iter()
        .filter_map(|server| {
            let name = text_at(server, "/name");

            if name.is_empty() {
                return None;
            }

            Some(AdapterEvent::McpServer(McpServerState {
                name: name.to_owned(),
                state: connection(server)?,
            }))
        })
        .collect()
}

impl Driver {
    pub(crate) fn ask_mcp_list(&mut self) {
        let Some(thread) = self.session.thread_id() else {
            return;
        };

        if self.mcp_listed {
            return;
        }

        self.mcp_listed = true;
        self.stdin.send(mcp_list_line(thread));
    }

    pub(crate) async fn on_mcp_list(
        &mut self,
        outcome: Result<Value, RpcError>,
    ) -> Option<Outcome> {
        let events = match outcome {
            Ok(result) => mcp_list_events(&result),
            Err(error) => {
                tracing::debug!(code = ?error.code, "codex mcp status list failed");

                Vec::new()
            }
        };

        if self.emit(events).await {
            return None;
        }

        Some(Outcome::ConsumerGone)
    }
}

#[cfg(test)]
#[path = "mcp-list-tests.rs"]
mod tests;
