#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::harness::Harness;
use serde_json::Value;
use support::mcp::McpWorld;
use support::mcp_chats::{chat_id, create_in as create, lead_in, summary};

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

fn message(chat: &str, key: &str) -> Value {
    serde_json::json!({ "key": key, "chat_id": chat, "text": "more work" })
}

#[tokio::test]
async fn lowering_the_parent_stops_messages_to_a_child_that_now_has_more_access() {
    let world = McpWorld::start_with(&[Harness::Opencode]).await;
    let lead = lead_in(&world, "full_access").await;
    let made = lead
        .mcp
        .ok("create_chat", create("k1", "opencode", "worktree"))
        .await;
    let child = made["chat_id"].as_str().unwrap();

    lead.mcp.ok("send_message", message(child, "m1")).await;
    world.set_mode(lead.chat, "ask").await;

    let refused = lead.mcp.call("send_message", message(child, "m2")).await;

    assert!(refused.is_error);
    assert!(refused.text.contains("more access"), "{}", refused.text);

    world.set_mode(lead.chat, "full_access").await;
    lead.mcp.ok("send_message", message(child, "m2")).await;
    world.server.stop();
}

#[tokio::test]
async fn a_child_sharing_the_folder_gets_messages_only_while_both_ask() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "ask").await;
    let made = lead
        .mcp
        .ok("create_chat", create("k1", "fake", "same_folder"))
        .await;
    let child = made["chat_id"].as_str().unwrap();

    world.set_mode(lead.chat, "auto_accept_edits").await;

    let refused = lead.mcp.call("send_message", message(child, "m1")).await;

    assert!(refused.is_error);
    assert!(
        refused.text.contains("both ask before acting"),
        "{}",
        refused.text
    );
    world.server.stop();
}

#[tokio::test]
async fn a_same_folder_child_runs_in_the_callers_worktree_not_the_project_root() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let lead = world.caller_in("[fake:hang] lead", "worktree").await;

    world.set_mode(lead.chat, "ask").await;

    let made = lead
        .mcp
        .ok("create_chat", create("k1", "fake", "same_folder"))
        .await;
    let child = chat_id(made["chat_id"].as_str().unwrap());
    let lead_cwd = world.started(lead.chat).await.cwd;

    assert_eq!(world.started(child).await.cwd, lead_cwd);
    world.server.stop();
}
