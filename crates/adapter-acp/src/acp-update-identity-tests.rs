use markhor_contract::adapter::AdapterEvent;
use serde_json::{Value, json};

use crate::acp_update::{Mapped, UpdateState, map_update};

fn events(update: Value, state: &mut UpdateState) -> Vec<AdapterEvent> {
    match map_update(&update, state) {
        Mapped::Events(events) => events,
        other => panic!("expected events, got {other:?}"),
    }
}

fn opened(state: &mut UpdateState, call: Value) {
    events(call, state);
}

#[test]
fn a_later_raw_input_updates_a_running_command() {
    let mut state = UpdateState::default();

    opened(
        &mut state,
        json!({
            "sessionUpdate": "tool_call", "toolCallId": "t1", "kind": "execute",
            "status": "pending", "title": "Terminal",
        }),
    );

    let update = events(
        json!({
            "sessionUpdate": "tool_call_update", "toolCallId": "t1",
            "status": "in_progress", "rawInput": { "command": "ls -la" },
        }),
        &mut state,
    );

    assert_eq!(
        update,
        [AdapterEvent::ToolUpdate {
            tool_id: "t1".to_owned(),
            name: "Bash".to_owned(),
            input: r#"{"command":"ls -la"}"#.to_owned(),
        }]
    );
}

#[test]
fn a_later_title_renames_a_tool_and_keeps_its_input() {
    let mut state = UpdateState::default();

    opened(
        &mut state,
        json!({
            "sessionUpdate": "tool_call", "toolCallId": "t1", "kind": "think",
            "rawInput": { "topic": "docs" },
        }),
    );

    let update = events(
        json!({
            "sessionUpdate": "tool_call_update", "toolCallId": "t1", "title": "Reading docs",
        }),
        &mut state,
    );

    assert_eq!(
        update,
        [AdapterEvent::ToolUpdate {
            tool_id: "t1".to_owned(),
            name: "Reading docs".to_owned(),
            input: r#"{"topic":"docs"}"#.to_owned(),
        }]
    );
}

#[test]
fn a_status_only_update_changes_nothing() {
    let mut state = UpdateState::default();

    opened(
        &mut state,
        json!({
            "sessionUpdate": "tool_call", "toolCallId": "t1", "kind": "execute",
            "rawInput": { "command": "ls" },
        }),
    );

    let update = map_update(
        &json!({
            "sessionUpdate": "tool_call_update", "toolCallId": "t1", "status": "in_progress",
        }),
        &mut state,
    );

    assert_eq!(
        update,
        Mapped::Ignored("tool_call_update:repeat".to_owned())
    );
}

#[test]
fn an_update_after_the_result_is_not_reported() {
    let mut state = UpdateState::default();

    opened(
        &mut state,
        json!({
            "sessionUpdate": "tool_call", "toolCallId": "t1", "kind": "execute",
            "rawInput": { "command": "ls" },
        }),
    );
    events(
        json!({
            "sessionUpdate": "tool_call_update", "toolCallId": "t1", "status": "completed",
        }),
        &mut state,
    );

    let late = map_update(
        &json!({
            "sessionUpdate": "tool_call_update", "toolCallId": "t1",
            "rawInput": { "command": "rm -rf x" },
        }),
        &mut state,
    );

    assert_eq!(late, Mapped::Ignored("tool_call_update:repeat".to_owned()));
}
