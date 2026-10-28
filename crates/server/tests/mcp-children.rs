#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use support::mcp_chats::*;

#[tokio::test]
async fn a_child_chat_is_a_normal_visible_chat_marked_as_started_by_its_parent() {
    let (world, lead) = start_with_lead().await;
    let child = child_of(&lead, "k1", "Write the changelog").await;
    let row = summary(&world, &child).await;

    assert_eq!(row["started_by"], json!(lead.chat));
    assert_eq!(row["project_id"], json!(world.project));
    assert!(
        summary(&world, &lead.chat.to_string())
            .await
            .get("started_by")
            .is_none()
    );

    let done = wait_idle(&lead, &child).await;

    assert_eq!(done["status"], "completed");
    assert!(
        done["reply"]
            .as_str()
            .unwrap()
            .contains("Write the changelog")
    );
    world.server.stop();
}

#[tokio::test]
async fn a_replayed_create_chat_key_makes_one_chat() {
    let (world, lead) = start_with_lead().await;
    let first = lead
        .mcp
        .ok("create_chat", create("same", "Do the thing"))
        .await;
    let again = lead
        .mcp
        .ok("create_chat", create("same", "Do the thing"))
        .await;
    let chats = lead.mcp.ok("list_chats", json!({})).await;
    let children = chats["chats"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|chat| chat["started_by"] == json!(lead.chat))
        .count();

    assert_eq!(first["chat_id"], again["chat_id"]);
    assert_eq!(again["replayed"], json!(true));
    assert_eq!(children, 1);
    world.server.stop();
}

#[tokio::test]
async fn the_same_key_with_another_prompt_is_refused_not_replayed() {
    let (world, lead) = start_with_lead().await;

    child_of(&lead, "same", "First prompt").await;

    let clash = lead
        .mcp
        .call("create_chat", create("same", "Other prompt"))
        .await;

    assert!(clash.is_error);
    assert!(clash.text.contains("different chat"), "{}", clash.text);
    world.server.stop();
}

#[tokio::test]
async fn a_child_cannot_start_chats_of_its_own() {
    let (world, lead) = start_with_lead().await;
    let child = child_of(&lead, "k1", "[fake:hang] stay live").await;
    let child_id = chat_id(&child);
    let attach = world.started(child_id).await.spawn.mcp.unwrap();
    let child_mcp = support::mcp::McpClient::at(&attach.url, attach.token.reveal());
    let refused = child_mcp.call("create_chat", create("deeper", "no")).await;

    assert!(refused.is_error);
    assert!(
        refused.text.contains("cannot start chats"),
        "{}",
        refused.text
    );
    world.server.stop();
}

#[tokio::test]
async fn a_fifth_live_child_is_refused_until_one_of_them_ends() {
    let (world, lead) = start_with_lead().await;
    let mut kids = Vec::new();

    for index in 0..4 {
        kids.push(child_of(&lead, &format!("k{index}"), "[fake:hang] hold").await);
    }

    let fifth = lead.mcp.call("create_chat", create("k4", "one more")).await;

    assert!(fifth.is_error);
    assert!(fifth.text.contains("at most 4"), "{}", fifth.text);
    lead.mcp
        .ok("stop_chat", json!({ "chat_id": kids[0] }))
        .await;

    let stopped = wait_idle(&lead, &kids[0]).await;
    let sixth = lead.mcp.call("create_chat", create("k5", "now room")).await;

    assert_eq!(stopped["status"], "interrupted");
    assert!(!sixth.is_error, "{}", sixth.text);
    world.server.stop();
}

#[tokio::test]
async fn the_seventh_new_chat_in_a_minute_is_refused_with_a_wait_time() {
    let (world, lead) = start_with_lead().await;

    for index in 0..6 {
        child_of(&lead, &format!("k{index}"), "quick one").await;
    }

    let seventh = lead.mcp.call("create_chat", create("k6", "too fast")).await;

    assert!(seventh.is_error);
    assert!(
        seventh.text.contains("6 new chats a minute"),
        "{}",
        seventh.text
    );
    world.server.stop();
}

#[tokio::test]
async fn a_message_sent_with_the_same_key_twice_queues_once() {
    let (world, lead) = start_with_lead().await;
    let child = child_of(&lead, "k1", "[fake:hang] hold").await;
    let args = json!({ "key": "m1", "chat_id": child, "text": "and also this" });
    let first = lead.mcp.ok("send_message", args.clone()).await;
    let again = lead.mcp.ok("send_message", args).await;

    assert_eq!(first["command_id"], again["command_id"]);
    assert_eq!(again["replayed"], json!(true));
    world.server.stop();
}

#[tokio::test]
async fn a_message_cannot_wake_a_finished_child_past_the_live_cap() {
    let (world, lead) = start_with_lead().await;
    let done = child_of(&lead, "done", "quick one").await;

    wait_idle(&lead, &done).await;

    for index in 0..4 {
        child_of(&lead, &format!("k{index}"), "[fake:hang] hold").await;
    }

    let refused = lead
        .mcp
        .call(
            "send_message",
            json!({ "key": "m1", "chat_id": done, "text": "again" }),
        )
        .await;

    assert!(refused.is_error);
    assert!(refused.text.contains("at most 4"), "{}", refused.text);
    world.server.stop();
}
