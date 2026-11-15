#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::{ConversationList, ConversationSummary};
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::client::Client;
use support::flow::{create_conversation, journal, of_type};
use support::server::TestServer;

fn started(dir: &std::path::Path) -> TestServer {
    TestServer::start(dir, FakeAdapter::new(Barriers::new()))
}

async fn summary(client: &Client, id: ConversationId) -> ConversationSummary {
    let list: ConversationList = client.get("/v1/conversations").await.json();

    list.conversations
        .into_iter()
        .find(|item| item.conversation_id == id)
        .unwrap()
}

async fn keep(client: &Client, id: ConversationId, on: bool) -> Value {
    let body = json!({ "mark": "keep_on_deck", "keep_on_deck": on });
    let reply = client
        .post(&format!("/v1/conversations/{id}/marks"), &body)
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

#[tokio::test]
async fn nothing_is_saved_until_a_device_saves_and_defaults_are_shown() {
    let dir = tempfile::tempdir().unwrap();
    let server = started(dir.path());
    let client = server.client();
    let read = client.get("/v1/settings/shelf").await;
    let body = read.value();

    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(body["configured"], json!(false));
    assert_eq!(body["after"], json!("3"));
    assert_eq!(body["keep_open_prs"], json!(true));
}

#[tokio::test]
async fn a_saved_choice_is_shared_and_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let server = started(dir.path());
    let saved = server
        .client()
        .post(
            "/v1/settings/shelf",
            &json!({ "after": "never", "keep_open_prs": false }),
        )
        .await;

    assert_eq!(saved.status, 200, "{}", saved.body);
    server.stop();

    let again = started(dir.path());
    let body = again.client().get("/v1/settings/shelf").await.value();

    assert_eq!(body["configured"], json!(true));
    assert_eq!(body["after"], json!("never"));
    assert_eq!(body["keep_open_prs"], json!(false));
}

#[tokio::test]
async fn an_unknown_choice_or_field_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = started(dir.path());
    let client = server.client();
    let bad = client
        .post(
            "/v1/settings/shelf",
            &json!({ "after": "5", "keep_open_prs": true }),
        )
        .await;
    let extra = client
        .post(
            "/v1/settings/shelf",
            &json!({ "after": "7", "keep_open_prs": true, "more": 1 }),
        )
        .await;
    let missing = client
        .post("/v1/settings/shelf", &json!({ "after": "7" }))
        .await;

    assert_eq!(bad.status, 400, "{}", bad.body);
    assert_eq!(extra.status, 400, "{}", extra.body);
    assert_eq!(missing.status, 400, "{}", missing.body);
    assert_eq!(
        client.get("/v1/settings/shelf").await.value()["configured"],
        json!(false)
    );
}

#[tokio::test]
async fn keep_on_deck_rides_the_summary_and_the_journal_once() {
    let dir = tempfile::tempdir().unwrap();
    let server = started(dir.path());
    let client = server.client();
    let id = create_conversation(&client).await;

    assert!(!summary(&client, id).await.marks.keep_on_deck);

    let first = keep(&client, id, true).await;
    let again = keep(&client, id, true).await;

    assert_eq!(first["replayed"], json!(false));
    assert_eq!(again["replayed"], json!(true));
    assert!(summary(&client, id).await.marks.keep_on_deck);
    assert_eq!(
        of_type(&journal(&client).await, "conversation.marked").len(),
        1
    );

    keep(&client, id, false).await;

    assert!(!summary(&client, id).await.marks.keep_on_deck);
}
