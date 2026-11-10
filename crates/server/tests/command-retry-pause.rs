#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::{Value, json};

use support::client::Client;
use support::control::{queue_state, resume};
use support::flow::{create_conversation, send, send_new, wait_status};
use support::recovery::database;
use support::server::TestServer;

/* web derives the same pair; see retry-derived-id.test.ts */
const ORIGINAL: &str = "01890a5d-ac96-774b-bcce-b302099a8057";
const RETRY_ID: &str = "638368b8-c50e-80b2-a83d-e30c7bf5a7ab";

fn id(text: &str) -> CommandId {
    serde_json::from_str(&format!("\"{text}\"")).unwrap()
}

fn fails() -> Script {
    Script::new()
        .session()
        .end(TurnEndStatus::Failed, Some("boom"))
}

async fn failed_original(
    client: &Client,
    adapter: &Arc<FakeAdapter>,
) -> (ConversationId, CommandId) {
    let chat = create_conversation(client).await;

    adapter.push_script(fails());
    assert_eq!(
        send(client, chat, id(ORIGINAL), "will fail").await.status,
        201
    );
    wait_status(client, chat, id(ORIGINAL), CommandStatus::Failed).await;

    (chat, id(ORIGINAL))
}

async fn send_again(client: &Client, command: CommandId) -> Value {
    let reply = client
        .post(&format!("/v1/commands/{command}/send-again"), &json!({}))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

async fn retry(client: &Client, chat: ConversationId, retry_id: &str, of: CommandId) -> u16 {
    let body = json!({ "command_id": retry_id, "kind": "queue_next", "text": "again",
        "settings": { "model": null }, "retry_of": of });

    client
        .post(&format!("/v1/conversations/{chat}/commands"), &body)
        .await
        .status
}

async fn paused(client: &Client, chat: ConversationId) -> Option<String> {
    let (_, reason) = queue_state(client, chat).await;

    reason
}

#[tokio::test]
async fn replaying_send_again_after_the_replacement_failed_leaves_its_pause() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = failed_original(&client, &adapter).await;

    adapter.push_script(fails());

    let replacement: CommandId =
        serde_json::from_value(send_again(&client, original).await["command_id"].clone()).unwrap();

    wait_status(&client, chat, replacement, CommandStatus::Failed).await;

    let waiting = send_new(&client, chat, "waits").await;

    send_again(&client, original).await;
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;

    assert_eq!(paused(&client, chat).await.as_deref(), Some("run failed"));
    assert_eq!(adapter.starts().len(), 2, "the queued work did not run");
    assert!(waiting != replacement);
}

#[tokio::test]
async fn send_again_clears_the_pause_of_the_failure_it_answers() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = failed_original(&client, &adapter).await;
    let waiting = send_new(&client, chat, "waits").await;

    send_again(&client, original).await;
    wait_status(&client, chat, waiting, CommandStatus::Completed).await;

    assert_eq!(paused(&client, chat).await, None);
}

#[tokio::test]
async fn a_retry_that_names_its_failure_resumes_in_the_same_accept() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = failed_original(&client, &adapter).await;

    assert_eq!(retry(&client, chat, RETRY_ID, original).await, 201);
    wait_status(&client, chat, id(RETRY_ID), CommandStatus::Completed).await;
    assert_eq!(paused(&client, chat).await, None);
}

#[tokio::test]
async fn a_retry_never_clears_a_pause_that_is_not_its_failures() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = failed_original(&client, &adapter).await;

    assert_eq!(resume(&client, chat).await, 200);

    adapter.push_script(Script::new().step(Step::CrashBeforeOutput));

    let unclear = send_new(&client, chat, "unclear").await;

    wait_status(&client, chat, unclear, CommandStatus::DispatchUnknown).await;

    let before = paused(&client, chat).await;

    assert_eq!(before.as_deref(), Some("dispatch unknown"));
    assert_eq!(retry(&client, chat, RETRY_ID, original).await, 201);
    assert_eq!(paused(&client, chat).await, before, "the pause stays");
}

#[tokio::test]
async fn a_pause_written_before_run_proofs_stays_for_resume() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = failed_original(&client, &adapter).await;

    database(dir.path())
        .execute(
            "UPDATE conversations SET queue_paused_reason = 'failed'",
            [],
        )
        .unwrap();

    assert_eq!(retry(&client, chat, RETRY_ID, original).await, 201);
    assert_eq!(paused(&client, chat).await.as_deref(), Some("failed"));
    assert_eq!(resume(&client, chat).await, 200);
    assert_eq!(paused(&client, chat).await, None);
}

#[tokio::test]
async fn a_retry_whose_id_is_not_derived_from_its_failure_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = failed_original(&client, &adapter).await;
    let stranger = CommandId::new_v7().to_string();

    assert_eq!(retry(&client, chat, &stranger, original).await, 400);
    assert_eq!(paused(&client, chat).await.as_deref(), Some("run failed"));
}
