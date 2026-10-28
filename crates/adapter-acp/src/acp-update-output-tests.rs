use serde_json::json;

use super::*;

fn text_part(text: &str) -> Value {
    json!([{ "type": "content", "content": { "type": "text", "text": text } }])
}

fn finished_output(events: Mapped) -> String {
    let Mapped::Events(events) = events else {
        panic!("expected events");
    };

    match events.last() {
        Some(AdapterEvent::ToolResult { output, .. }) => output.clone(),
        other => panic!("expected a result, got {other:?}"),
    }
}

#[test]
fn a_status_only_completion_keeps_the_output_sent_while_it_ran() {
    let mut state = UpdateState::default();

    map_update(
        &json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "kind": "execute",
                 "status": "pending", "rawInput": { "command": "ls" } }),
        &mut state,
    );
    map_update(
        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
                 "status": "in_progress", "content": text_part("a.txt") }),
        &mut state,
    );

    let done = map_update(
        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
                 "status": "completed" }),
        &mut state,
    );

    assert_eq!(finished_output(done), "a.txt");
}

#[test]
fn a_later_content_update_replaces_the_earlier_one() {
    let mut state = UpdateState::default();

    map_update(
        &json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "kind": "execute",
                 "status": "in_progress", "content": text_part("half") }),
        &mut state,
    );

    let done = map_update(
        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
                 "status": "completed", "content": text_part("whole") }),
        &mut state,
    );

    assert_eq!(finished_output(done), "whole");
}

#[test]
fn a_two_mebibyte_result_reaches_the_server_whole() {
    let big = "x".repeat(2 * 1024 * 1024);
    let done = map_update(
        &json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "kind": "execute",
                 "status": "completed", "content": text_part(&big) }),
        &mut UpdateState::default(),
    );

    assert_eq!(finished_output(done).len(), big.len());
}
