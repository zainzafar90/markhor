#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use support::mcp::McpWorld;
use support::mcp_chats::lead_in;
use support::schedule::task;

fn proposal(extra: Value) -> Value {
    let mut args = json!({
        "key": "t1", "name": "Nightly check", "prompt": "run the checks",
        "schedule": { "kind": "every", "minutes": 60 }, "time_zone": "UTC"
    });

    args.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());

    args
}

#[tokio::test]
async fn a_proposed_task_keeps_the_agent_and_model_it_names() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let extra = json!({ "agent": "fake", "model": "fake-model", "effort": "high" });
    let made = lead.mcp.ok("schedule_task", proposal(extra)).await;
    let stored = task(&world.client, made["task_id"].as_str().unwrap()).await;

    assert_eq!(stored["target"]["harness"], "fake");
    assert_eq!(stored["target"]["model"], "fake-model");
    assert_eq!(stored["target"]["effort"], "high");
    world.server.stop();
}

#[tokio::test]
async fn a_proposed_task_without_a_choice_follows_the_defaults() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let made = lead.mcp.ok("schedule_task", proposal(json!({}))).await;
    let stored = task(&world.client, made["task_id"].as_str().unwrap()).await;

    assert_eq!(stored["target"]["harness"], Value::Null);
    assert_eq!(stored["target"]["model"], Value::Null);
    world.server.stop();
}

#[tokio::test]
async fn an_agent_choice_for_this_chat_is_refused() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let extra = json!({ "target": "this_chat", "agent": "fake" });
    let refused = lead.mcp.call("schedule_task", proposal(extra)).await;

    assert!(refused.is_error);
    assert!(refused.text.contains("new_chat"), "{}", refused.text);
    world.server.stop();
}
