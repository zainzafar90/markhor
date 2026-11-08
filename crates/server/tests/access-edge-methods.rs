#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::client::Client;
use support::server::TestServer;

const DRAFT: &str = "/v1/projects/00000000-0000-7000-8000-000000000000/prs/1/drafts";
const CHUNK: &str = "/v1/attachments/00000000-0000-7000-8000-000000000000/content";

async fn spend_shared_bucket(client: &Client) {
    let missing = ConversationId::new_v7();
    let path = format!("/v1/conversations/{missing}/queue/resume");
    let mut spent = 0;

    while client.post(&path, &json!({})).await.status != 429 {
        spent += 1;
        assert!(spent < 200, "limit never applied");
    }
}

#[tokio::test]
async fn put_and_delete_spend_the_same_mutation_limit_as_post() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();

    spend_shared_bucket(&client).await;

    assert_eq!(client.send("PUT", DRAFT, &[], Some("{}")).await.status, 429);
    assert_eq!(client.send("DELETE", DRAFT, &[], None).await.status, 429);
    assert_eq!(client.get("/v1/conversations").await.status, 200);
}

#[tokio::test]
async fn upload_chunks_do_not_spend_the_mutation_limit() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();

    spend_shared_bucket(&client).await;

    assert_ne!(client.send("PUT", CHUNK, &[], Some("x")).await.status, 429);
}

#[tokio::test]
async fn presence_beats_have_their_own_bucket() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let beat = json!({ "subscription_id": ConversationId::new_v7(), "conversation_id": null });

    spend_shared_bucket(&client).await;

    assert_eq!(client.post("/v1/push/presence", &beat).await.status, 200);

    let mut sent = 0;

    while client.post("/v1/push/presence", &beat).await.status == 200 {
        sent += 1;
        assert!(sent < 300, "presence limit never applied");
    }

    assert!(sent >= 100, "own bucket allows a burst, got {sent}");
}
