#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Script;
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::block::ConversationList;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::json;

use support::bookmark::block_id;
use support::control::resume;
use support::flow::{create_conversation, send_new, wait_status};
use support::handoff::{pick, say, start, switch_to};
use support::rewind::{rewind, shown};

async fn model_of(client: &support::client::Client, chat: ConversationId) -> String {
    let list: ConversationList = client.get("/v1/conversations").await.json();

    list.conversations
        .iter()
        .find(|summary| summary.conversation_id == chat)
        .unwrap()
        .default_model
        .clone()
}

#[tokio::test]
async fn a_rewind_back_restores_the_model_the_turn_ran_on_not_the_one_it_was_queued_with() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.track_native_turns();
    agents.codex.track_native_turns();
    agents.claude.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("boom")),
    );
    client
        .post(
            &format!("/v1/conversations/{chat}/settings"),
            &json!({ "default_model": "opus" }),
        )
        .await;

    let failed = send_new(&client, chat, "fails").await;

    wait_status(&client, chat, failed, CommandStatus::Failed).await;

    let queued = send_new(&client, chat, "waits").await;
    let body = json!({
        "harness": "claude", "model": "sonnet", "fresh": true,
        "last_ordinal": shown(&client, chat).await,
    });

    assert_eq!(switch_to(&client, chat, body).await.status, 200);
    assert_eq!(resume(&client, chat).await, 200);
    wait_status(&client, chat, queued, CommandStatus::Completed).await;
    pick(&client, chat, "codex").await;

    let second = say(&client, chat, "two").await;
    let expected = shown(&client, chat).await;
    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(second),
        expected,
        None,
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(model_of(&client, chat).await, "sonnet");
    server.stop();
}
