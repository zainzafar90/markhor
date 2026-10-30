#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::ConversationList;
use markhor_contract::chat_settings::ChatSettingsReply;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::{ErrorCode, ErrorReply};
use serde_json::{Value, json};

use support::client::{Client, HttpReply};
use support::flow::create_conversation;
use support::server::TestServer;

async fn pick(client: &Client, id: ConversationId, body: Value) -> HttpReply {
    client
        .post(&format!("/v1/conversations/{id}/settings"), &body)
        .await
}

async fn listed(client: &Client, id: ConversationId) -> (String, u64) {
    let list: ConversationList = client.get("/v1/conversations").await.json();
    let chat = list
        .conversations
        .into_iter()
        .find(|chat| chat.conversation_id == id)
        .unwrap();

    (chat.default_model, chat.settings_revision)
}

#[tokio::test]
async fn a_change_from_the_current_revision_is_accepted_and_moves_it() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = create_conversation(&client).await;

    assert_eq!(listed(&client, id).await, ("default".to_owned(), 0));

    let body = json!({ "default_model": "opus", "expected_settings_revision": 0 });
    let first: ChatSettingsReply = pick(&client, id, body).await.json();

    assert!(!first.replayed);
    assert!(first.settings_revision > 0);
    assert_eq!(
        listed(&client, id).await,
        ("opus".to_owned(), first.settings_revision)
    );

    let body =
        json!({ "default_model": "sonnet", "expected_settings_revision": first.settings_revision });
    let second: ChatSettingsReply = pick(&client, id, body).await.json();

    assert!(second.settings_revision > first.settings_revision);
    assert_eq!(second.default_model, "sonnet");
}

#[tokio::test]
async fn a_change_from_a_stale_revision_conflicts_and_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = create_conversation(&client).await;
    let newer: ChatSettingsReply = pick(
        &client,
        id,
        json!({ "default_model": "sonnet", "expected_settings_revision": 0 }),
    )
    .await
    .json();
    let stale = pick(
        &client,
        id,
        json!({ "default_model": "opus", "expected_settings_revision": 0 }),
    )
    .await;
    let error: ErrorReply = stale.json();

    assert_eq!(stale.status, 409);
    assert_eq!(error.error, ErrorCode::SettingsConflict);
    assert_eq!(
        listed(&client, id).await,
        ("sonnet".to_owned(), newer.settings_revision)
    );
}

#[tokio::test]
async fn the_same_value_from_a_stale_revision_replays_without_moving_it() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = create_conversation(&client).await;
    let body = json!({ "default_model": "opus", "expected_settings_revision": 0 });
    let first: ChatSettingsReply = pick(&client, id, body.clone()).await.json();
    let again: ChatSettingsReply = pick(&client, id, body).await.json();

    assert!(again.replayed);
    assert_eq!(again.settings_revision, first.settings_revision);
    assert_eq!(again.default_model, "opus");
}

#[tokio::test]
async fn a_write_without_a_revision_still_applies_for_old_callers() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = create_conversation(&client).await;

    pick(&client, id, json!({ "default_model": "opus" })).await;

    let reply = pick(&client, id, json!({ "default_model": "haiku" })).await;

    assert_eq!(reply.status, 200);
    assert_eq!(listed(&client, id).await.0, "haiku");
}
