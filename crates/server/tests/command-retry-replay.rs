#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::json;

use support::client::Client;
use support::control::{queue_state, resume};
use support::flow::{create_conversation, send, send_new, wait_status};
use support::server::TestServer;

/* web derives the same pair; see retry-derived-id.test.ts */
const ORIGINAL: &str = "01890a5d-ac96-774b-bcce-b302099a8057";
const RETRY_ID: &str = "638368b8-c50e-80b2-a83d-e30c7bf5a7ab";

fn id(text: &str) -> CommandId {
    serde_json::from_str(&format!("\"{text}\"")).unwrap()
}

async fn failed_original(
    client: &Client,
    adapter: &Arc<FakeAdapter>,
) -> (ConversationId, CommandId) {
    let chat = create_conversation(client).await;

    adapter.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("boom")),
    );
    assert_eq!(send(client, chat, id(ORIGINAL), "again").await.status, 201);
    wait_status(client, chat, id(ORIGINAL), CommandStatus::Failed).await;

    (chat, id(ORIGINAL))
}

async fn retry(client: &Client, chat: ConversationId, of: CommandId) -> u16 {
    let body = json!({ "command_id": RETRY_ID, "kind": "queue_next", "text": "again",
        "settings": { "model": null }, "retry_of": of });

    client
        .post(&format!("/v1/conversations/{chat}/commands"), &body)
        .await
        .status
}

async fn paused(client: &Client, chat: ConversationId) -> Option<String> {
    queue_state(client, chat).await.1
}

#[tokio::test]
async fn a_replayed_retry_resumes_the_pause_its_first_accept_left() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = failed_original(&client, &adapter).await;

    assert_eq!(send(&client, chat, id(RETRY_ID), "again").await.status, 201);
    assert_eq!(paused(&client, chat).await.as_deref(), Some("run failed"));
    assert_eq!(retry(&client, chat, original).await, 200);
    wait_status(&client, chat, id(RETRY_ID), CommandStatus::Completed).await;
    assert_eq!(paused(&client, chat).await, None);
    assert_eq!(retry(&client, chat, original).await, 200, "and again");
}

#[tokio::test]
async fn a_replayed_retry_never_clears_a_pause_set_on_purpose() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = failed_original(&client, &adapter).await;

    assert_eq!(resume(&client, chat).await, 200);
    adapter.push_script(Script::new().step(Step::CrashBeforeOutput));

    let unclear = send_new(&client, chat, "unclear").await;

    wait_status(&client, chat, unclear, CommandStatus::DispatchUnknown).await;
    assert_eq!(send(&client, chat, id(RETRY_ID), "again").await.status, 201);
    assert_eq!(retry(&client, chat, original).await, 200);
    assert_eq!(
        paused(&client, chat).await.as_deref(),
        Some("dispatch unknown")
    );
}

#[tokio::test]
async fn a_retry_naming_another_chats_failure_is_refused_and_keeps_the_id_free() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = failed_original(&client, &adapter).await;
    let other = create_conversation(&client).await;

    assert_eq!(retry(&client, other, original).await, 400);
    assert_eq!(retry(&client, chat, original).await, 201, "the id is free");
    wait_status(&client, chat, id(RETRY_ID), CommandStatus::Completed).await;
}

#[tokio::test]
async fn a_retry_naming_a_command_that_did_not_fail_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let fine = send_new(&client, chat, "fine").await;

    wait_status(&client, chat, fine, CommandStatus::Completed).await;
    assert_eq!(retry(&client, chat, fine).await, 400);
    assert_eq!(retry(&client, chat, id(ORIGINAL)).await, 400, "unknown");
}

#[tokio::test]
async fn send_again_refuses_a_derived_id_held_by_another_chats_command() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (_, original) = failed_original(&client, &adapter).await;
    let other = create_conversation(&client).await;

    assert_eq!(send(&client, other, id(RETRY_ID), "else").await.status, 201);

    let reply = client
        .post(&format!("/v1/commands/{original}/send-again"), &json!({}))
        .await;

    assert_eq!(reply.status, 409, "{}", reply.body);
}
