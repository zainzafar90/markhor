use markhor_contract::adapter::AdapterEvent;
use markhor_contract::ids::NativeSessionId;
use markhor_contract::mcp_server_state::{McpConnection, McpServerState};

use crate::normalize::Normalizer;
use crate::wire::parse_frame;

const SESSION: &str = "0190f0a0-0000-7000-8000-000000000001";

fn init_events(servers: &str) -> Vec<AdapterEvent> {
    let mut normalizer = Normalizer::new(&NativeSessionId(SESSION.into()));
    let line = format!(
        r#"{{"type":"system","subtype":"init","model":"m","session_id":"{SESSION}"{servers}}}"#
    );

    normalizer.frame(parse_frame(&line).unwrap(), false).events
}

fn server(name: &str, state: McpConnection) -> AdapterEvent {
    AdapterEvent::McpServer(McpServerState {
        name: name.into(),
        state,
    })
}

#[test]
fn init_reports_each_mcp_server_with_its_state() {
    let events = init_events(
        r#","mcp_servers":[{"name":"github","status":"connected"},{"name":"linear","status":"needs-auth"},{"name":"x","status":"odd"}]"#,
    );

    assert_eq!(events.len(), 4);
    assert_eq!(events[1], server("github", McpConnection::Connected));
    assert_eq!(events[2], server("linear", McpConnection::NeedsAuth));
    assert_eq!(events[3], server("x", McpConnection::Unknown));
}

#[test]
fn init_without_servers_adds_nothing() {
    assert_eq!(init_events("").len(), 1);
    assert_eq!(init_events(r#","mcp_servers":[]"#).len(), 1);
    assert_eq!(init_events(r#","mcp_servers":null"#).len(), 1);
}

#[test]
fn a_malformed_server_entry_is_skipped_not_fatal() {
    let events =
        init_events(r#","mcp_servers":[{"status":"connected"},{"name":"ok","status":"failed"}]"#);

    assert_eq!(events.len(), 2);
    assert_eq!(events[1], server("ok", McpConnection::Failed));
}
