#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::agent_mcp::{ProjectAgentTools, ProjectAgentToolsReply};
use markhor_contract::event::{Event, EventEnvelope};
use serde_json::json;

#[test]
fn a_request_without_show_reads_as_off() {
    let parsed: ProjectAgentTools = serde_json::from_value(json!({ "enabled": true })).unwrap();

    assert!(parsed.enabled);
    assert!(!parsed.show);
}

#[test]
fn a_request_with_an_unknown_field_is_still_refused() {
    let parsed =
        serde_json::from_value::<ProjectAgentTools>(json!({ "enabled": true, "extra": 1 }));

    assert!(parsed.is_err());
}

#[test]
fn a_reply_from_an_older_server_reads_show_as_off() {
    let parsed: ProjectAgentToolsReply = serde_json::from_value(json!({
        "environment_id": "01920000-0000-7000-8000-00000000e001",
        "project_id": "01920000-0000-7000-8000-000000001001",
        "enabled": true
    }))
    .unwrap();

    assert!(parsed.enabled);
    assert!(!parsed.show);
}

#[test]
fn an_old_journal_row_replays_with_show_off() {
    let parsed: EventEnvelope = serde_json::from_value(json!({
        "environment_id": "01920000-0000-7000-8000-00000000e001",
        "journal_generation": 1,
        "seq": 33,
        "conversation_id": null,
        "run_id": null,
        "command_id": null,
        "at": "2026-10-24T03:05:00Z",
        "type": "project.agent_tools_changed",
        "data": {
            "project_id": "01920000-0000-7000-8000-000000001001",
            "enabled": true,
            "device": "01920000-0000-7000-8000-00000000d00a"
        }
    }))
    .unwrap();

    match parsed.event {
        Event::ProjectAgentToolsChanged(change) => {
            assert!(change.enabled);
            assert!(!change.show);
        }
        other => panic!("wrong event: {other:?}"),
    }
}

#[test]
fn a_request_or_reply_without_own_mcp_reads_as_off() {
    let request: ProjectAgentTools =
        serde_json::from_value(json!({ "enabled": true, "show": true })).unwrap();
    let reply: ProjectAgentToolsReply = serde_json::from_value(json!({
        "environment_id": "01920000-0000-7000-8000-00000000e001",
        "project_id": "01920000-0000-7000-8000-000000001001",
        "enabled": true
    }))
    .unwrap();

    assert!(!request.own_mcp);
    assert!(!reply.own_mcp);
}
