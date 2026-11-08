/* item shapes from T3 Code (MIT): subagent and subagent_v2 codex transcripts */
use markhor_contract::adapter::AdapterEvent;
use serde_json::{Value, json};

use crate::normalize::Normalizer;
use crate::normalize_tests::events;

fn spawn(status: &str, receivers: Value, states: Value) -> Value {
    json!({
        "type": "collabAgentToolCall", "id": "exec-1", "tool": "spawnAgent", "status": status,
        "senderThreadId": "th", "receiverThreadIds": receivers,
        "prompt": "Read package.json.\nDo not modify files.", "model": "gpt-5.6-luna",
        "reasoningEffort": "medium", "agentsStates": states,
    })
}

fn call(id: &str, input: Value) -> AdapterEvent {
    AdapterEvent::ToolCall {
        tool_id: id.into(),
        name: "Agent".into(),
        input: input.to_string(),
    }
}

#[test]
fn a_spawn_opens_an_agent_call_and_closes_it_with_the_agents_state() {
    let mut normalizer = Normalizer::default();
    let started = spawn("inProgress", json!([]), json!({}));
    let done = spawn(
        "completed",
        json!(["a1"]),
        json!({ "a1": { "status": "pendingInit", "message": null } }),
    );

    let opened = events(&mut normalizer, "item/started", json!({ "item": started }));
    let closed = events(&mut normalizer, "item/completed", json!({ "item": done }));

    let AdapterEvent::ToolCall { name, input, .. } = &opened[0] else {
        panic!("not a call: {opened:?}");
    };
    let input: Value = serde_json::from_str(input).unwrap();

    assert_eq!(name, "Agent");
    assert_eq!(input["description"], "Read package.json.");
    assert_eq!(input["tool"], "spawnAgent");
    assert_eq!(input["model"], "gpt-5.6-luna");
    assert_eq!(
        closed,
        [AdapterEvent::ToolResult {
            tool_id: "exec-1".into(),
            is_error: false,
            output: "pendingInit".into(),
        }]
    );
}

#[test]
fn a_wait_shows_what_each_agent_answered() {
    let mut normalizer = Normalizer::default();
    let item = json!({
        "type": "collabAgentToolCall", "id": "w1", "tool": "wait", "status": "completed",
        "senderThreadId": "th", "receiverThreadIds": ["a1"], "prompt": null, "model": null,
        "agentsStates": { "a1": { "status": "completed", "message": "package.json summary" } },
    });

    events(&mut normalizer, "item/started", json!({ "item": item }));
    let closed = events(&mut normalizer, "item/completed", json!({ "item": item }));

    assert_eq!(
        closed,
        [AdapterEvent::ToolResult {
            tool_id: "w1".into(),
            is_error: false,
            output: "package.json summary".into(),
        }]
    );
}

#[test]
fn a_failed_collab_call_is_an_error() {
    let mut normalizer = Normalizer::default();
    let item = json!({
        "type": "collabAgentToolCall", "id": "w2", "tool": "closeAgent", "status": "failed",
        "senderThreadId": "th", "receiverThreadIds": [], "agentsStates": {},
    });
    let closed = events(&mut normalizer, "item/completed", json!({ "item": item }));

    assert_eq!(
        closed[0],
        call(
            "w2",
            json!({ "description": "close sub-agent", "tool": "closeAgent" })
        )
    );
    assert!(matches!(
        closed[1],
        AdapterEvent::ToolResult { is_error: true, .. }
    ));
}

#[test]
fn a_sub_agent_activity_is_one_short_agent_row() {
    let mut normalizer = Normalizer::default();
    let item = json!({
        "type": "subAgentActivity", "id": "call_1", "kind": "started",
        "agentThreadId": "a1", "agentPath": "/root/say_hello",
    });

    let opened = events(&mut normalizer, "item/started", json!({ "item": item }));
    let closed = events(&mut normalizer, "item/completed", json!({ "item": item }));

    assert_eq!(
        opened,
        [call(
            "call_1",
            json!({ "description": "say_hello started" })
        )]
    );
    assert_eq!(
        closed,
        [AdapterEvent::ToolResult {
            tool_id: "call_1".into(),
            is_error: false,
            output: String::new(),
        }]
    );
}

#[test]
fn a_finished_sub_agent_reads_as_finished() {
    let mut normalizer = Normalizer::default();
    let item = json!({
        "type": "subAgentActivity", "id": "done-1", "kind": "completed",
        "agentThreadId": "a1", "agentPath": "/root/say_hello",
    });

    assert_eq!(
        events(&mut normalizer, "item/started", json!({ "item": item })),
        [call(
            "done-1",
            json!({ "description": "say_hello finished" })
        )]
    );
}

#[test]
fn a_spawn_with_no_prompt_still_has_a_description() {
    let mut normalizer = Normalizer::default();
    let item = json!({
        "type": "collabAgentToolCall", "id": "s2", "tool": "spawnAgent", "status": "inProgress",
        "senderThreadId": "th", "receiverThreadIds": [], "prompt": null, "agentsStates": {},
    });

    assert_eq!(
        events(&mut normalizer, "item/started", json!({ "item": item })),
        [call(
            "s2",
            json!({ "description": "start sub-agent", "tool": "spawnAgent" })
        )]
    );
}
