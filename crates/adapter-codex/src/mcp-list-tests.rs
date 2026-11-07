use markhor_contract::adapter::AdapterEvent;
use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use serde_json::json;

use super::{mcp_list_events, mcp_list_line};

fn server(name: &str, state: McpConnection) -> AdapterEvent {
    AdapterEvent::McpServer(McpServerState {
        name: name.into(),
        state,
    })
}

#[test]
fn the_request_asks_for_auth_on_this_thread_only() {
    let line: serde_json::Value = serde_json::from_str(&mcp_list_line("th")).unwrap();

    assert_eq!(line["method"], "mcpServerStatus/list");
    assert_eq!(line["params"]["threadId"], "th");
    assert_eq!(line["params"]["detail"], "toolsAndAuthOnly");
}

#[test]
fn a_logged_out_server_needs_sign_in_and_signed_in_ones_stay_quiet() {
    let result = json!({
        "data": [
            { "name": "Neon", "authStatus": "bearerToken", "runtimeStatus": null },
            { "name": "node_repl", "authStatus": "unsupported", "runtimeStatus": null },
            { "name": "linear", "authStatus": "notLoggedIn", "runtimeStatus": null },
            { "name": "sentry", "authStatus": "oAuth", "runtimeStatus": "authenticationRequired" },
        ],
        "nextCursor": null,
    });

    assert_eq!(
        mcp_list_events(&result),
        vec![
            server("linear", McpConnection::NeedsAuth),
            server("sentry", McpConnection::NeedsAuth),
        ]
    );
}

#[test]
fn a_running_state_beats_the_auth_status() {
    let result = json!({
        "data": [
            { "name": "a", "authStatus": "notLoggedIn", "runtimeStatus": "connected" },
            { "name": "b", "authStatus": "oAuth", "runtimeStatus": "starting" },
            { "name": "c", "authStatus": "oAuth", "runtimeStatus": "cancelled" },
            { "name": "d", "authStatus": "oAuth", "runtimeStatus": "disabled" },
            { "name": "e", "authStatus": "oAuth", "runtimeStatus": "notStarted" },
        ],
    });

    assert_eq!(
        mcp_list_events(&result),
        vec![
            server("a", McpConnection::Connected),
            server("b", McpConnection::Pending),
            server("c", McpConnection::Failed),
            server("d", McpConnection::Disabled),
        ]
    );
}

#[test]
fn a_nameless_or_malformed_list_says_nothing() {
    assert!(mcp_list_events(&json!({ "data": [{ "authStatus": "notLoggedIn" }] })).is_empty());
    assert!(mcp_list_events(&json!(null)).is_empty());
}
