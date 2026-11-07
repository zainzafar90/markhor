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
        Ok(vec![
            server("github", McpConnection::Connected),
            server("slow", McpConnection::Pending),
            server("off", McpConnection::Disabled),
            server("broken", McpConnection::Failed),
            server("linear", McpConnection::NeedsAuth),
            server("odd", McpConnection::Unknown),
        ])
    );
}

#[test]
fn only_a_valid_empty_list_is_an_empty_snapshot() {
    assert_eq!(
        mcp_servers(&json!({ "location": {}, "data": [] })),
        Ok(vec![])
    );
}

#[test]
fn a_malformed_envelope_or_entry_is_an_error() {
    let connected = json!({ "name": "ok", "status": { "status": "connected" } });

    assert!(mcp_servers(&json!({})).is_err());
    assert!(mcp_servers(&json!(null)).is_err());
    assert!(
        mcp_servers(&json!({ "data": [connected, { "status": { "status": "connected" } }] }))
            .is_err()
    );
    assert!(mcp_servers(&json!({ "data": [{ "name": "x" }] })).is_err());
}
