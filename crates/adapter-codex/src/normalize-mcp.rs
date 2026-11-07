use markhor_contract::adapter::AdapterEvent;
use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use serde_json::Value;

use crate::wire::text_at;

/* an update without a name says nothing */
pub(super) fn mcp_event(params: &Value) -> Vec<AdapterEvent> {
    let name = text_at(params, "/name");

    if name.is_empty() {
        return Vec::new();
    }

    vec![AdapterEvent::McpServer(McpServerState {
        name: name.to_owned(),
        state: McpConnection::from_agent_text(text_at(params, "/status")),
    })]
}
