use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use serde_json::json;

use super::mcp_servers;

fn server(name: &str, state: McpConnection) -> McpServerState {
    McpServerState {
        name: name.into(),
        state,
    }
}

/* shape from opencode 2.2.1 GET /api/mcp (Mcp.Server) */
#[test]
fn every_status_maps_to_a_connection_state() {
    let reply = json!({
        "location": { "directory": "/work" },
        "data": [
            { "name": "github", "status": { "status": "connected" } },
            { "name": "slow", "status": { "status": "pending" } },
            { "name": "off", "status": { "status": "disabled" } },
            { "name": "broken", "status": { "status": "failed", "error": "boom" }, "title": "Broken" },
            { "name": "linear", "status": { "status": "needs_auth", "error": "sign in" }, "integrationID": "int_1" },
            { "name": "odd", "status": { "status": "paused" } },
        ],
    });

    assert_eq!(
        mcp_servers(&reply),
        vec![
            server("github", McpConnection::Connected),
            server("slow", McpConnection::Pending),
            server("off", McpConnection::Disabled),
            server("broken", McpConnection::Failed),
            server("linear", McpConnection::NeedsAuth),
            server("odd", McpConnection::Unknown),
        ]
    );
}

#[test]
fn an_empty_or_malformed_reply_lists_nothing() {
    assert!(mcp_servers(&json!({ "location": {}, "data": [] })).is_empty());
    assert!(mcp_servers(&json!({ "data": [{ "status": { "status": "connected" } }] })).is_empty());
    assert!(mcp_servers(&json!(null)).is_empty());
}
