#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::block::ConversationList;
use markhor_contract::harness::Harness;
use markhor_contract::ids::GroupId;
use serde_json::json;

use support::acp::AcpWorld;
use support::groups::{Target, body, chat_count, post_group, states};

#[tokio::test]
async fn a_group_may_fan_out_to_a_configured_acp_agent() {
    let world = AcpWorld::start(json!({})).await;
    let client = world.client();
    let targets = [Target::acp("hermes").ask(), Target::new("fake").ask()];
    let reply = post_group(
        &client,
        &body(GroupId::new_v7(), None, "in_folder", &targets),
    )
    .await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(states(&reply), ["started", "started"]);

    let list: ConversationList = client.get("/v1/conversations").await.json();
    let acp = list
        .conversations
        .iter()
        .find(|chat| chat.conversation_id == targets[0].chat)
        .unwrap();

    assert_eq!(acp.harness, Harness::Acp);
    assert_eq!(acp.acp_agent.as_ref().map(|id| id.as_str()), Some("hermes"));
}

#[tokio::test]
async fn an_unknown_acp_agent_fails_its_member_and_makes_no_chat() {
    let world = AcpWorld::start(json!({})).await;
    let client = world.client();
    let targets = [Target::acp("gemini").ask(), Target::new("fake").ask()];
    let reply = post_group(
        &client,
        &body(GroupId::new_v7(), None, "in_folder", &targets),
    )
    .await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(states(&reply), ["failed", "started"]);
    assert!(reply.body.contains("gemini"), "{}", reply.body);
    assert_eq!(chat_count(&client).await, 1);
}

#[tokio::test]
async fn an_acp_target_without_an_agent_is_refused_whole() {
    let world = AcpWorld::start(json!({})).await;
    let client = world.client();
    let targets = [Target::new("acp").ask(), Target::new("fake").ask()];
    let reply = post_group(
        &client,
        &body(GroupId::new_v7(), None, "in_folder", &targets),
    )
    .await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert_eq!(chat_count(&client).await, 0);
}
