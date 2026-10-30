#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use support::flow::journal;
use support::mcp_chats::*;

#[tokio::test]
async fn the_server_lists_exactly_ten_tools_each_marked_read_only_or_not() {
    let (world, lead) = start_with_lead().await;
    let init = lead
        .mcp
        .rpc("initialize", json!({ "protocolVersion": "2025-06-18" }))
        .await;
    let listed = lead.mcp.rpc("tools/list", json!({})).await;
    let tools = listed["result"]["tools"].as_array().unwrap();

    assert_eq!(init["result"]["serverInfo"]["name"], "markhor");
    assert_eq!(tools.len(), 10);
    assert!(
        tools
            .iter()
            .all(|tool| tool["annotations"]["readOnlyHint"].is_boolean())
    );
    world.server.stop();
}

#[tokio::test]
async fn whoami_names_the_callers_own_chat_and_project() {
    let (world, lead) = start_with_lead().await;
    let me = lead.mcp.ok("whoami", json!({})).await;

    assert_eq!(me["chat_id"], json!(lead.chat));
    assert_eq!(me["project"]["id"], json!(world.project));
    assert_eq!(me["can_start_chats"], json!(true));
    world.server.stop();
}

#[tokio::test]
async fn every_call_is_journaled_in_the_callers_chat_without_the_token_or_the_prompt() {
    let (world, lead) = start_with_lead().await;
    let token = world.started(lead.chat).await.spawn.mcp.unwrap().token;

    lead.mcp.ok("whoami", json!({})).await;
    lead.mcp
        .call("read_chat", json!({ "chat_id": lead.chat }))
        .await;
    lead.mcp.call("nope", json!({})).await;
    child_of(&lead, "k1", "a secret prompt about dragons").await;

    let events = journal(&world.client).await;
    let calls: Vec<_> = events
        .iter()
        .filter(|event| serde_json::to_value(&event.event).unwrap()["type"] == "mcp.tool_called")
        .collect();
    let text = serde_json::to_string(&calls).unwrap();

    assert_eq!(calls.len(), 4, "{text}");
    assert!(
        calls
            .iter()
            .all(|call| call.conversation_id == Some(lead.chat))
    );
    assert!(text.contains("\"outcome\":\"refused\""));
    assert!(!text.contains(token.reveal()));
    assert!(!text.contains("dragons"));
    world.server.stop();
}

#[tokio::test]
async fn the_token_is_never_written_to_the_database() {
    let (world, lead) = start_with_lead().await;
    let token = world.started(lead.chat).await.spawn.mcp.unwrap().token;

    lead.mcp.ok("whoami", json!({})).await;

    let dir = world.server.data_dir.clone();
    let bytes: Vec<u8> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().contains("sqlite"))
        .flat_map(|entry| std::fs::read(entry.path()).unwrap_or_default())
        .collect();
    let needle = token.reveal().as_bytes();

    assert!(!bytes.windows(needle.len()).any(|window| window == needle));
    world.server.stop();
}

#[tokio::test]
async fn an_unknown_argument_or_tool_is_refused_in_plain_words() {
    let (world, lead) = start_with_lead().await;
    let extra = lead.mcp.call("whoami", json!({})).await;
    let bad = lead
        .mcp
        .call(
            "create_chat",
            json!({ "key": "k", "agent": "fake", "prompt": "p", "mode": "full_access" }),
        )
        .await;
    let unknown = lead.mcp.call("approve_tool", json!({})).await;

    assert!(!extra.is_error);
    assert!(bad.is_error);
    assert!(bad.text.contains("unknown field"), "{}", bad.text);
    assert!(unknown.is_error);
    world.server.stop();
}
