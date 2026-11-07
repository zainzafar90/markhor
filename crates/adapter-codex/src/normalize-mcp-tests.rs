use markhor_contract::adapter::AdapterEvent;
use markhor_contract::mcp_server_state::{McpConnection, McpServerState};
use serde_json::{Value, json};

use crate::normalize::Normalizer;

fn startup(params: Value) -> Vec<AdapterEvent> {
    Normalizer::default()
        .notification(
            "mcpServer/startupStatus/updated",
            &params,
            Some("th"),
            false,
        )
        .events
}

fn server(name: &str, state: McpConnection) -> AdapterEvent {
    AdapterEvent::McpServer(McpServerState {
        name: name.into(),
        state,
    })
}

#[test]
fn a_startup_update_reports_the_server_state() {
    let ready = json!({ "threadId": "th", "name": "github", "status": "ready" });
    let failed = json!({ "name": "linear", "status": "failed", "error": "boom" });

    assert_eq!(
        startup(ready),
        vec![server("github", McpConnection::Connected)]
    );
    assert_eq!(
        startup(failed),
        vec![server("linear", McpConnection::Failed)]
    );
}

#[test]
fn a_failure_that_needs_a_new_sign_in_reports_needs_auth() {
    let expired = json!({
        "name": "linear",
        "status": "failed",
        "failureReason": "reauthenticationRequired",
    });

    assert_eq!(
        startup(expired),
        vec![server("linear", McpConnection::NeedsAuth)]
    );
}

#[test]
fn a_startup_update_without_a_name_says_nothing() {
    assert!(startup(json!({ "status": "ready" })).is_empty());
}

#[test]
fn another_threads_startup_update_is_ignored() {
    let other = json!({ "threadId": "child", "name": "x", "status": "ready" });

    assert!(startup(other).is_empty());
}
