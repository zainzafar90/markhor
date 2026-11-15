use std::time::Instant;

use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind};
use serde_json::json;

use super::*;

fn map(update: Value) -> Mapped {
    map_update(&update, &mut UpdateState::default())
}

#[test]
fn message_and_thought_chunks_become_reply_and_thinking_deltas() {
    let text = map(json!({
        "sessionUpdate": "agent_message_chunk",
        "content": { "type": "text", "text": "hello" },
    }));
    let thought = map(json!({
        "sessionUpdate": "agent_thought_chunk",
        "content": { "type": "text", "text": "hmm" },
    }));

    assert_eq!(
        text,
        Mapped::Events(vec![AdapterEvent::TextDelta("hello".to_owned())])
    );
    assert_eq!(
        thought,
        Mapped::Events(vec![AdapterEvent::ReasoningDelta("hmm".to_owned())])
    );
}

#[test]
fn an_image_chunk_is_ignored_and_counted_not_shown_as_empty_text() {
    let image = map(json!({
        "sessionUpdate": "agent_message_chunk",
        "content": { "type": "image", "data": "AAAA", "mimeType": "image/png" },
    }));

    assert_eq!(
        image,
        Mapped::Ignored("agent_message_chunk:non-text".to_owned())
    );
}

#[test]
fn a_tool_call_then_its_completion_gives_one_call_and_one_result() {
    let mut state = UpdateState::default();
    let opened = map_update(
        &json!({
            "sessionUpdate": "tool_call", "toolCallId": "t1", "kind": "execute",
            "status": "in_progress", "rawInput": { "command": "ls" },
        }),
        &mut state,
    );
    let done = map_update(
        &json!({
            "sessionUpdate": "tool_call_update", "toolCallId": "t1", "status": "completed",
            "content": [{ "type": "content", "content": { "type": "text", "text": "a b" } }],
        }),
        &mut state,
    );
    let again = map_update(
        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1", "status": "completed" }),
        &mut state,
    );

    assert!(matches!(&opened, Mapped::Events(events) if events.len() == 1));
    assert_eq!(
        done,
        Mapped::Events(vec![AdapterEvent::ToolResult {
            tool_id: "t1".to_owned(),
            is_error: false,
            output: "a b".to_owned()
        }])
    );
    assert_eq!(
        again,
        Mapped::Ignored("tool_call_update:repeat".to_owned()),
        "a finished call is never reopened or finished twice"
    );
}

#[test]
fn a_call_that_arrives_already_failed_gives_the_call_and_an_error_result() {
    let Mapped::Events(events) = map(json!({
        "sessionUpdate": "tool_call", "toolCallId": "t2", "kind": "read",
        "status": "failed", "locations": [{ "path": "/x" }],
    })) else {
        panic!("expected events");
    };

    assert!(matches!(events[0], AdapterEvent::ToolCall { .. }));
    assert!(matches!(
        events[1],
        AdapterEvent::ToolResult { is_error: true, .. }
    ));
}

#[test]
fn an_update_for_a_call_never_opened_opens_it_first() {
    let Mapped::Events(events) = map(json!({
        "sessionUpdate": "tool_call_update", "toolCallId": "t3", "kind": "edit",
        "status": "completed",
    })) else {
        panic!("expected events");
    };

    assert_eq!(events.len(), 2);
}

#[test]
fn a_plan_becomes_a_todo_list_tool_pair_with_a_fresh_id_each_time() {
    let mut state = UpdateState::default();
    let plan = json!({
        "sessionUpdate": "plan",
        "entries": [
            { "content": "write", "status": "in_progress", "priority": "high" },
            { "content": "test", "status": "pending", "priority": "low" },
        ],
    });
    let Mapped::Events(first) = map_update(&plan, &mut state) else {
        panic!("expected events");
    };
    let Mapped::Events(second) = map_update(&plan, &mut state) else {
        panic!("expected events");
    };

    let AdapterEvent::ToolCall {
        tool_id,
        name,
        input,
    } = &first[0]
    else {
        panic!("expected a tool call");
    };

    assert_eq!((tool_id.as_str(), name.as_str()), ("plan:1", "TodoWrite"));
    assert_eq!(
        input,
        r#"{"todos":[{"content":"write","status":"in_progress"},{"content":"test","status":"pending"}]}"#
    );
    assert!(matches!(&second[0], AdapterEvent::ToolCall { tool_id, .. } if tool_id == "plan:2"));
}

#[test]
fn usage_becomes_the_context_meter_and_zero_size_means_unknown_window() {
    assert_eq!(
        map(json!({ "sessionUpdate": "usage_update", "used": 900, "size": 200000 })),
        Mapped::Events(vec![AdapterEvent::Context(ContextFill {
            used_tokens: 900,
            window_tokens: Some(200_000)
        })])
    );
    assert_eq!(
        map(json!({ "sessionUpdate": "usage_update", "used": 5, "size": 0 })),
        Mapped::Events(vec![AdapterEvent::Context(ContextFill {
            used_tokens: 5,
            window_tokens: None
        })])
    );
}

#[test]
fn other_updates_are_ignored_by_kind_only() {
    for kind in ["current_mode_update", "user_message_chunk", "mystery"] {
        assert_eq!(
            map(json!({ "sessionUpdate": kind })),
            Mapped::Ignored(kind.to_owned())
        );
    }
}

#[test]
fn a_command_list_update_becomes_a_commands_event() {
    let mapped = map(json!({
        "sessionUpdate": "available_commands_update",
        "availableCommands": [{ "name": "/plan", "description": "Plan it" }],
    }));

    assert_eq!(
        mapped,
        Mapped::Events(vec![AdapterEvent::Commands(vec![AgentCommand {
            name: "plan".to_owned(),
            description: Some("Plan it".to_owned()),
            kind: AgentCommandKind::Command,
        }])])
    );
}

#[test]
fn ten_thousand_chunks_map_with_a_p95_under_fifty_microseconds() {
    let update = json!({
        "sessionUpdate": "agent_message_chunk",
        "content": { "type": "text", "text": "some streamed words " },
    });
    let mut state = UpdateState::default();
    let mut times: Vec<u128> = (0..10_000)
        .map(|_| {
            let start = Instant::now();
            let mapped = map_update(&update, &mut state);

            assert!(matches!(mapped, Mapped::Events(_)));
            start.elapsed().as_nanos()
        })
        .collect();

    times.sort_unstable();

    let p95 = times[times.len() * 95 / 100];

    assert!(p95 < 50_000, "p95 {p95} ns");
}

#[test]
fn a_completed_call_with_an_image_sends_the_image_before_its_result() {
    let mut state = UpdateState::default();
    let update = json!({
        "sessionUpdate": "tool_call_update",
        "toolCallId": "t1",
        "kind": "read",
        "status": "completed",
        "content": [{ "type": "content", "content": { "type": "image", "data": "aGk=", "mimeType": "image/png" } }],
    });
    let Mapped::Events(events) = map_update(&update, &mut state) else {
        panic!("expected events");
    };

    assert!(matches!(events[0], AdapterEvent::ToolCall { .. }));
    assert!(matches!(&events[1], AdapterEvent::ToolImages { images, .. } if images.len() == 1));
    assert!(matches!(events[2], AdapterEvent::ToolResult { .. }));
    assert_eq!(state.retained_bytes, "t1".len());
}
