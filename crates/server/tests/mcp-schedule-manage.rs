#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use support::mcp::McpWorld;
use support::mcp_chats::lead_in;
use support::schedule::task;

fn proposal() -> Value {
    json!({
        "key": "t1", "name": "Nightly check", "prompt": "run the checks",
        "schedule": { "kind": "every", "minutes": 60 }, "time_zone": "UTC",
        "agent": "fake"
    })
}

#[tokio::test]
async fn an_agent_deletes_its_own_task_by_key() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;

    lead.mcp.ok("schedule_task", proposal()).await;

    let gone = lead
        .mcp
        .ok("schedule_task", json!({ "action": "delete", "key": "t1" }))
        .await;
    let listed = lead.mcp.ok("list_scheduled_tasks", json!({})).await;

    assert_eq!(gone["deleted"], json!(true));
    assert!(listed["tasks"].as_array().unwrap().is_empty());
    world.server.stop();
}

#[tokio::test]
async fn an_agent_cannot_delete_or_run_a_task_it_did_not_make() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let other = world.caller("[fake:hang] other").await;

    world.set_mode(other.chat, "ask").await;
    lead.mcp.ok("schedule_task", proposal()).await;

    for action in ["delete", "run_now"] {
        let refused = other
            .mcp
            .call("schedule_task", json!({ "action": action, "key": "t1" }))
            .await;

        assert!(refused.is_error, "{action}");
    }

    let listed = lead.mcp.ok("list_scheduled_tasks", json!({})).await;

    assert_eq!(listed["tasks"].as_array().unwrap().len(), 1);
    world.server.stop();
}

#[tokio::test]
async fn run_now_waits_for_a_person_to_turn_the_task_on() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let made = lead.mcp.ok("schedule_task", proposal()).await;
    let id = made["task_id"].as_str().unwrap();
    let args = json!({ "action": "run_now", "key": "t1" });
    let refused = lead.mcp.call("schedule_task", args.clone()).await;

    assert!(refused.is_error);
    assert!(refused.text.contains("enable"), "{}", refused.text);

    let version = task(&world.client, id).await["version"].clone();
    let enabled = world
        .client
        .post(
            &format!("/v1/schedule/tasks/{id}/enabled"),
            &json!({ "expected_version": version, "enabled": true }),
        )
        .await;

    assert_eq!(enabled.status, 200, "{}", enabled.body);

    let ran = lead.mcp.ok("schedule_task", args).await;

    assert_eq!(ran["task_id"], json!(id));
    assert!(ran["run_id"].is_string());
    world.server.stop();
}

#[tokio::test]
async fn an_unknown_action_is_refused() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let refused = lead
        .mcp
        .call("schedule_task", json!({ "action": "wipe", "key": "t1" }))
        .await;

    assert!(refused.is_error);
    world.server.stop();
}

#[tokio::test]
async fn a_retried_run_now_replays_the_same_run() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let made = lead.mcp.ok("schedule_task", proposal()).await;
    let id = made["task_id"].as_str().unwrap();
    let version = task(&world.client, id).await["version"].clone();

    world
        .client
        .post(
            &format!("/v1/schedule/tasks/{id}/enabled"),
            &json!({ "expected_version": version, "enabled": true }),
        )
        .await;

    let args = json!({ "action": "run_now", "key": "t1" });
    let first = lead.mcp.ok_id(7, "schedule_task", args.clone()).await;
    let retry = lead.mcp.ok_id(7, "schedule_task", args.clone()).await;
    let again = lead.mcp.ok_id(8, "schedule_task", args).await;

    assert_eq!(first["run_id"], retry["run_id"]);
    assert_ne!(first["run_id"], again["run_id"]);
    world.server.stop();
}

#[tokio::test]
async fn a_new_connection_reusing_a_request_id_launches_a_new_run() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let made = lead.mcp.ok("schedule_task", proposal()).await;
    let id = made["task_id"].as_str().unwrap();
    let version = task(&world.client, id).await["version"].clone();

    world
        .client
        .post(
            &format!("/v1/schedule/tasks/{id}/enabled"),
            &json!({ "expected_version": version, "enabled": true }),
        )
        .await;

    let args = json!({ "action": "run_now", "key": "t1" });
    let first = lead.mcp.ok_id(7, "schedule_task", args.clone()).await;

    lead.mcp.rpc("initialize", json!({})).await;

    let after = lead.mcp.ok_id(7, "schedule_task", args.clone()).await;
    let retry = lead.mcp.ok_id(7, "schedule_task", args).await;

    assert_ne!(first["run_id"], after["run_id"]);
    assert_eq!(after["run_id"], retry["run_id"]);
    world.server.stop();
}
