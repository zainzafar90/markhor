#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::chat_settings::{ChatSettingsReply, Subagents};
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::{ErrorCode, ErrorReply};
use markhor_contract::write::ConversationCreatedReply;
use serde_json::json;

use support::client::Client;
use support::flow::{send_new, set_subagents, wait_status};
use support::server::TestServer;

async fn create(client: &Client, body: serde_json::Value) -> ConversationCreatedReply {
    let reply = client.post("/v1/conversations", &body).await;

    assert!(matches!(reply.status, 200 | 201), "{}", reply.body);
    reply.json()
}

#[tokio::test]
async fn codex_starts_off_others_on_and_a_choice_wins() {
    let dir = tempfile::tempdir().unwrap();
    let fakes = [
        Harness::Claude,
        Harness::Codex,
        Harness::Opencode,
        Harness::Pi,
        Harness::Cursor,
    ]
    .map(|harness| (harness, FakeAdapter::new(Barriers::new())));
    let server = TestServer::start_harnesses(dir.path(), fakes.to_vec());
    let client = server.client();

    for (harness, expected) in [
        ("claude", Subagents::On),
        ("codex", Subagents::Off),
        ("opencode", Subagents::On),
        ("pi", Subagents::Off),
        ("cursor", Subagents::Off),
    ] {
        let id = ConversationId::new_v7();
        let body = json!({ "conversation_id": id, "harness": harness });

        assert_eq!(
            create(&client, body.clone()).await.subagents,
            expected,
            "{harness}"
        );
        assert_eq!(create(&client, body).await.subagents, expected, "replay");
    }

    let chosen = ConversationId::new_v7();
    let body = json!({ "conversation_id": chosen, "harness": "codex", "subagents": "on" });

    assert_eq!(create(&client, body).await.subagents, Subagents::On);

    let changed = json!({ "conversation_id": chosen, "harness": "codex", "subagents": "off" });
    let conflict: ErrorReply = client.post("/v1/conversations", &changed).await.json();

    assert_eq!(conflict.error, ErrorCode::ConversationIdConflict);
}

#[tokio::test]
async fn the_setting_reaches_every_turn_and_a_change_warns_once() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let id = ConversationId::new_v7();

    create(
        &client,
        json!({ "conversation_id": id, "subagents": "off" }),
    )
    .await;

    let before_any_turn: ChatSettingsReply = set_subagents(&client, id, "on").await.json();

    assert!(!before_any_turn.replayed && !before_any_turn.uncached_reread);

    for text in ["one", "two"] {
        let command = send_new(&client, id, text).await;

        wait_status(&client, id, command, CommandStatus::Completed).await;
    }

    let switched: ChatSettingsReply = set_subagents(&client, id, "off").await.json();
    let again: ChatSettingsReply = set_subagents(&client, id, "off").await.json();
    let command = send_new(&client, id, "three").await;

    wait_status(&client, id, command, CommandStatus::Completed).await;

    let seen: Vec<Subagents> = adapter
        .starts()
        .iter()
        .map(|start| start.subagents)
        .collect();

    assert!(switched.uncached_reread && !switched.replayed);
    assert!(again.replayed && !again.uncached_reread);
    assert_eq!(seen, [Subagents::On, Subagents::On, Subagents::Off]);
    assert_eq!(set_subagents(&client, id, "auto").await.status, 400);
    assert_eq!(
        set_subagents(&client, ConversationId::new_v7(), "on")
            .await
            .status,
        404
    );
}
