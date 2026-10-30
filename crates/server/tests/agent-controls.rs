#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::block::{ConversationList, ConversationSummary};
use markhor_contract::chat_settings::ChatSettingsReply;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::client::Client;
use support::controls_flow::{controls_flow, move_before, set_controls};
use support::flow::create_conversation;
use support::server::TestServer;

async fn summary(client: &Client, id: ConversationId) -> ConversationSummary {
    let list: ConversationList = client.get("/v1/conversations").await.json();

    list.conversations
        .into_iter()
        .find(|chat| chat.conversation_id == id)
        .unwrap()
}

async fn chat_for(client: &Client, harness: &str) -> ConversationId {
    let id = ConversationId::new_v7();
    let body = json!({ "conversation_id": id, "harness": harness });

    assert_eq!(client.post("/v1/conversations", &body).await.status, 201);

    id
}

fn every_agent() -> TestServer {
    let dir = tempfile::tempdir().unwrap().keep();
    let fakes = [
        Harness::Claude,
        Harness::Codex,
        Harness::Opencode,
        Harness::Pi,
        Harness::Cursor,
    ]
    .map(|harness| (harness, FakeAdapter::new(Barriers::new())));

    TestServer::start_harnesses(&dir, fakes.to_vec())
}

#[tokio::test]
async fn each_agent_starts_in_the_mode_it_uses_natively() {
    let server = every_agent();
    let client = server.client();

    for (harness, mode) in [
        ("claude", PermissionMode::Ask),
        ("codex", PermissionMode::AutoAcceptEdits),
        ("opencode", PermissionMode::FullAccess),
        ("pi", PermissionMode::FullAccess),
        ("cursor", PermissionMode::FullAccess),
    ] {
        let chat = summary(&client, chat_for(&client, harness).await).await;

        assert_eq!(chat.permission_mode, mode, "{harness}");
        assert_eq!(
            (chat.plan, chat.effort.as_str()),
            (PlanMode::Off, "default")
        );
    }
}

#[tokio::test]
async fn a_control_the_agent_has_no_native_mechanism_for_is_refused() {
    let server = every_agent();
    let client = server.client();

    for (harness, body) in [
        ("pi", json!({ "permission_mode": "ask" })),
        ("pi", json!({ "plan": "on" })),
        ("cursor", json!({ "permission_mode": "ask" })),
        ("cursor", json!({ "permission_mode": "auto_accept_edits" })),
        ("codex", json!({ "plan": "on" })),
        ("opencode", json!({ "permission_mode": "auto" })),
        ("claude", json!({ "effort": "-high" })),
    ] {
        let chat = chat_for(&client, harness).await;

        assert_eq!(
            set_controls(&client, chat, body.clone()).await,
            400,
            "{harness} {body}"
        );
    }

    for harness in ["opencode", "cursor"] {
        let chat = chat_for(&client, harness).await;

        assert_eq!(
            set_controls(&client, chat, json!({ "plan": "on" })).await,
            200,
            "{harness}"
        );
    }
}

#[tokio::test]
async fn a_stale_revision_only_conflicts_on_the_field_it_changes() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = create_conversation(&client).await;
    let path = format!("/v1/conversations/{id}/settings");
    let model = json!({ "default_model": "opus", "expected_settings_revision": 0 });
    let model: ChatSettingsReply = client.post(&path, &model).await.json();
    let mode = json!({ "permission_mode": "full_access", "expected_settings_revision": 0 });
    let mode = client.post(&path, &mode).await;

    assert_eq!(mode.status, 200, "{}", mode.body);

    let mode: ChatSettingsReply = mode.json();

    assert_eq!(mode.default_model, "opus", "the newer model survives");
    assert_eq!(mode.permission_mode, PermissionMode::FullAccess);

    let stale_model = json!({ "default_model": "haiku", "expected_settings_revision": 0 });

    assert_eq!(client.post(&path, &stale_model).await.status, 409);

    let stale_mode =
        json!({ "permission_mode": "ask", "expected_settings_revision": model.settings_revision });

    assert_eq!(client.post(&path, &stale_mode).await.status, 409);
}

#[tokio::test]
async fn queued_messages_run_edited_and_in_their_new_order() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = controls_flow(&client, &adapter).await;
    let summary = summary(&client, chat).await;
    let other = create_conversation(&client).await;
    let elsewhere = support::flow::send_new(&client, other, "elsewhere").await;

    assert_eq!(summary.permission_mode, PermissionMode::Ask);
    assert_eq!(
        move_before(&client, elsewhere, None).await,
        400,
        "it already ran"
    );
}
