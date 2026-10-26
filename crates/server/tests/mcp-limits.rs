#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use support::mcp::{Caller, McpWorld};
use zenro_contract::harness::Harness;

async fn summary(world: &McpWorld, chat: &str) -> Value {
    let list = world.client.get("/v1/conversations").await.value();

    list["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["conversation_id"] == json!(chat))
        .cloned()
        .unwrap()
}

fn create(key: &str, agent: &str, folder: &str) -> Value {
    json!({ "key": key, "agent": agent, "prompt": "[fake:hang] hold", "folder": folder })
}

async fn lead_in(world: &McpWorld, mode: &str) -> Caller {
    world.set_tools(true).await;

    let lead = world.caller("[fake:hang] lead").await;

    world.set_mode(lead.chat, mode).await;

    lead
}

#[tokio::test]
async fn a_child_of_an_ask_chat_cannot_be_made_with_full_access() {
    let world = McpWorld::start_with(&[Harness::Opencode]).await;
    let lead = lead_in(&world, "ask").await;
    let made = lead
        .mcp
        .ok("create_chat", create("k1", "opencode", "worktree"))
        .await;
    let row = summary(&world, made["chat_id"].as_str().unwrap()).await;

    assert_eq!(row["permission_mode"], "ask");
    world.server.stop();
}

#[tokio::test]
async fn a_parent_in_full_access_leaves_the_childs_own_start_alone() {
    let world = McpWorld::start_with(&[Harness::Opencode]).await;
    let lead = lead_in(&world, "full_access").await;
    let made = lead
        .mcp
        .ok("create_chat", create("k1", "opencode", "worktree"))
        .await;
    let row = summary(&world, made["chat_id"].as_str().unwrap()).await;

    assert_eq!(row["permission_mode"], "full_access");
    world.server.stop();
}

#[tokio::test]
async fn an_agent_whose_only_mode_is_above_the_parents_is_refused_not_raised() {
    let world = McpWorld::start_with(&[Harness::Pi]).await;
    let lead = lead_in(&world, "ask").await;
    let refused = lead
        .mcp
        .call("create_chat", create("k1", "pi", "worktree"))
        .await;

    assert!(refused.is_error);
    assert!(
        refused.text.contains("no mode at or below"),
        "{}",
        refused.text
    );
    world.server.stop();
}

#[tokio::test]
async fn the_same_folder_is_refused_unless_the_parent_and_child_both_ask() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "auto_accept_edits").await;
    let refused = lead
        .mcp
        .call("create_chat", create("k1", "fake", "same_folder"))
        .await;

    assert!(refused.is_error);
    assert!(
        refused.text.contains("both ask before acting"),
        "{}",
        refused.text
    );

    world.set_mode(lead.chat, "ask").await;

    let allowed = lead
        .mcp
        .ok("create_chat", create("k2", "fake", "same_folder"))
        .await;
    let row = summary(&world, allowed["chat_id"].as_str().unwrap()).await;

    assert_eq!(row["worktree_id"], Value::Null);
    world.server.stop();
}

#[tokio::test]
async fn an_agent_this_server_does_not_run_is_refused_by_name() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let refused = lead
        .mcp
        .call("create_chat", create("k1", "codex", "worktree"))
        .await;

    assert!(refused.is_error);
    assert!(refused.text.contains("not enabled"), "{}", refused.text);
    world.server.stop();
}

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
