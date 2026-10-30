#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::reply::{ErrorCode, ErrorReply};
use serde_json::json;

use support::client::{Client, HttpReply};
use support::flow::{create_conversation, journal, of_type};
use support::server::TestServer;

fn longest() -> String {
    "m".repeat(128)
}

fn rejected_models() -> Vec<String> {
    vec![
        String::new(),
        "m".repeat(129),
        "-m".to_owned(),
        "--help".to_owned(),
        "a\u{7}b".to_owned(),
        "a\nb".to_owned(),
        "a\0b".to_owned(),
        "a b".to_owned(),
    ]
}

async fn set_default(client: &Client, id: ConversationId, model: &str) -> HttpReply {
    let path = format!("/v1/conversations/{id}/settings");

    client.post(&path, &json!({ "default_model": model })).await
}

async fn send_with(client: &Client, id: ConversationId, model: &str) -> HttpReply {
    let path = format!("/v1/conversations/{id}/commands");
    let body = json!({
        "command_id": CommandId::new_v7(),
        "kind": "queue_next",
        "text": "hi",
        "settings": { "model": model },
    });

    client.post(&path, &body).await
}

fn assert_invalid(reply: &HttpReply, what: &str) {
    assert_eq!(reply.status, 400, "{what}: {}", reply.body);

    let error: ErrorReply = reply.json();

    assert_eq!(error.error, ErrorCode::Invalid, "{what}");
}

#[tokio::test]
async fn both_endpoints_take_128_chars_and_reject_the_same_bad_ids() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = create_conversation(&client).await;

    assert_eq!(set_default(&client, id, &longest()).await.status, 200);
    assert_eq!(send_with(&client, id, &longest()).await.status, 201);

    for bad in rejected_models() {
        assert_invalid(
            &set_default(&client, id, &bad).await,
            &format!("settings {bad:?}"),
        );
        assert_invalid(
            &send_with(&client, id, &bad).await,
            &format!("command {bad:?}"),
        );
    }

    let events = journal(&client).await;

    assert_eq!(
        of_type(&events, "command.accepted").len(),
        1,
        "nothing bad stored"
    );
}
