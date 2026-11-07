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

fn state(name: &str, state: McpConnection) -> McpServerState {
    McpServerState {
        name: name.into(),
        state,
    }
}

fn snapshot(events: &[AdapterEvent]) -> Vec<McpServerState> {
    match &events[1] {
        AdapterEvent::McpSnapshot(servers) => servers.clone(),
        other => panic!("expected a snapshot, got {other:?}"),
    }
}

#[test]
fn init_reports_the_full_server_list_as_one_snapshot() {
    let events = init_events(
        r#","mcp_servers":[{"name":"github","status":"connected"},{"name":"linear","status":"needs-auth"},{"name":"x","status":"odd"}]"#,
    );

    assert_eq!(events.len(), 2);
    assert_eq!(
        snapshot(&events),
        vec![
            state("github", McpConnection::Connected),
            state("linear", McpConnection::NeedsAuth),
            state("x", McpConnection::Unknown),
        ]
    );
}

#[test]
fn init_without_servers_still_marks_an_empty_snapshot() {
    for servers in ["", r#","mcp_servers":[]"#, r#","mcp_servers":null"#] {
        let events = init_events(servers);

        assert_eq!(events.len(), 2);
        assert!(snapshot(&events).is_empty());
    }
}

#[test]
fn a_malformed_server_entry_is_skipped_not_fatal() {
    let events =
        init_events(r#","mcp_servers":[{"status":"connected"},{"name":"ok","status":"failed"}]"#);

    assert_eq!(snapshot(&events), vec![state("ok", McpConnection::Failed)]);
}
