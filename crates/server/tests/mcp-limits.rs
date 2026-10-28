#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use support::mcp::McpWorld;
use support::mcp_chats::{create_in as create, lead_in};

#[tokio::test]
async fn a_thirteenth_chat_in_a_day_from_one_parent_is_refused() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let db = world.database();

    for index in 0..12 {
        db.execute(
            "INSERT INTO agent_creations (result_id, parent_conversation_id, kind, created_at)
             VALUES (?1, ?2, 'chat', ?3)",
            rusqlite::params![format!("seed-{index}"), lead.chat.to_string(), now],
        )
        .unwrap();
    }

    let refused = lead
        .mcp
        .call("create_chat", create("k1", "fake", "worktree"))
        .await;

    assert!(refused.is_error);
    assert!(
        refused.text.contains("12 new chats a day"),
        "{}",
        refused.text
    );
    world.server.stop();
}

#[tokio::test]
async fn a_seventeenth_live_agent_made_chat_on_the_server_is_refused() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    for parent in 0..4 {
        let lead = world.caller(&format!("[fake:hang] lead {parent}")).await;

        for child in 0..4 {
            lead.mcp
                .ok(
                    "create_chat",
                    create(&format!("k{child}"), "fake", "worktree"),
                )
                .await;
        }
    }

    let last = world.caller("[fake:hang] last").await;
    let refused = last
        .mcp
        .call("create_chat", create("k0", "fake", "worktree"))
        .await;

    assert!(refused.is_error);
    assert!(refused.text.contains("already runs 16"), "{}", refused.text);
    world.server.stop();
}

#[tokio::test]
async fn a_proposed_task_is_saved_paused_and_made_by_an_agent() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let args = json!({
        "key": "t1", "name": "Nightly check", "prompt": "run the checks",
        "schedule": { "kind": "every", "minutes": 60 }, "time_zone": "UTC"
    });
    let made = lead.mcp.ok("schedule_task", args.clone()).await;
    let again = lead.mcp.ok("schedule_task", args).await;
    let listed = lead.mcp.ok("list_scheduled_tasks", json!({})).await;
    let tasks = listed["tasks"].as_array().unwrap();

    assert_eq!(made["enabled"], json!(false));
    assert_eq!(made["paused_reason"], "waiting for your OK");
    assert_eq!(made["task_id"], again["task_id"]);
    assert_eq!(again["replayed"], json!(true));
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0]["created_by"], "agent");
    world.server.stop();
}

#[tokio::test]
async fn a_sixth_proposed_task_in_a_day_is_refused() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;

    for index in 0..5 {
        lead.mcp
            .ok(
                "schedule_task",
                json!({
                    "key": format!("t{index}"), "name": "Check", "prompt": "go",
                    "schedule": { "kind": "every", "minutes": 60 }, "time_zone": "UTC"
                }),
            )
            .await;
    }

    let sixth = lead
        .mcp
        .call(
            "schedule_task",
            json!({
                "key": "t5", "name": "Check", "prompt": "go",
                "schedule": { "kind": "every", "minutes": 60 }, "time_zone": "UTC"
            }),
        )
        .await;

    assert!(sixth.is_error);
    assert!(sixth.text.contains("at most 5"), "{}", sixth.text);
    world.server.stop();
}

#[tokio::test]
async fn chats_and_tasks_of_another_project_are_not_listed() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let other =
        support::workspace::make_repo(&support::workspace::home(&world.server).join("other"));
    let project = support::workspace::open_project(&world.client, &other).await;
    let (stranger, _) = support::workspace::new_chat(&world.client, project, "in_folder").await;
    let listed = lead.mcp.ok("list_chats", json!({})).await;
    let ids: Vec<&Value> = listed["chats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|chat| &chat["chat_id"])
        .collect();

    assert!(ids.contains(&&json!(lead.chat)));
    assert!(!ids.contains(&&json!(stranger)));
    world.server.stop();
}

#[tokio::test]
async fn list_agents_answers_with_an_agents_array() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let agents = lead.mcp.ok("list_agents", json!({})).await;

    assert!(agents["agents"].is_array(), "{agents}");
    world.server.stop();
}

#[tokio::test]
async fn a_flood_of_unknown_tool_names_is_journaled_only_up_to_the_call_limit() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;

    for _ in 0..130 {
        lead.mcp.call("nope", json!({})).await;
    }

    let written = support::flow::journal(&world.client)
        .await
        .iter()
        .filter(|event| serde_json::to_value(&event.event).unwrap()["type"] == "mcp.tool_called")
        .count();

    assert!(written <= 121, "{written} journal rows");
    world.server.stop();
}
