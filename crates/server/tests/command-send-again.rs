#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::{Value, json};

use support::attachment::{PNG, upload};
use support::client::Client;
use support::flow::{command_status, create_conversation, head, queue_next, send_new, wait_status};
use support::server::TestServer;

async fn send_again(client: &Client, command: CommandId) -> (u16, Value) {
    let reply = client
        .post(&format!("/v1/commands/{command}/send-again"), &json!({}))
        .await;

    (reply.status, reply.value())
}

fn new_id(reply: &(u16, Value)) -> CommandId {
    assert_eq!(reply.0, 200, "{}", reply.1);

    serde_json::from_value(reply.1["command_id"].clone()).unwrap()
}

async fn unknown_command(
    adapter: &std::sync::Arc<FakeAdapter>,
    client: &Client,
) -> (ConversationId, CommandId) {
    adapter.push_script(Script::new().step(Step::CrashBeforeOutput));

    let chat = create_conversation(client).await;
    let command = send_new(client, chat, "unclear").await;

    wait_status(client, chat, command, CommandStatus::DispatchUnknown).await;

    (chat, command)
}

#[tokio::test]
async fn send_again_after_unknown_cancels_it_and_runs_one_new_command() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = unknown_command(&adapter, &client).await;
    let first = send_again(&client, original).await;
    let fresh = new_id(&first);
    let second = send_again(&client, original).await;

    assert_ne!(fresh, original);
    assert_eq!(new_id(&second), fresh, "a repeat returns the same command");
    wait_status(&client, chat, fresh, CommandStatus::Completed).await;
    assert_eq!(
        command_status(&client, chat, original).await,
        CommandStatus::Cancelled
    );
    assert_eq!(
        adapter.starts().len(),
        2,
        "original plus exactly one resend"
    );
}

#[tokio::test]
async fn concurrent_send_again_creates_exactly_one_command_and_one_run() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, original) = unknown_command(&adapter, &client).await;
    let (a, b, c) = tokio::join!(
        send_again(&client, original),
        send_again(&client, original),
        send_again(&client, original),
    );
    let fresh = new_id(&a);

    assert_eq!(new_id(&b), fresh);
    assert_eq!(new_id(&c), fresh);
    wait_status(&client, chat, fresh, CommandStatus::Completed).await;
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    assert_eq!(adapter.starts().len(), 2, "original plus one resend");
}

#[tokio::test]
async fn retry_after_a_failed_run_creates_one_command_and_keeps_the_original() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    adapter.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("boom")),
    );

    let original = send_new(&client, chat, "will fail").await;

    wait_status(&client, chat, original, CommandStatus::Failed).await;

    let (a, b) = tokio::join!(send_again(&client, original), send_again(&client, original));
    let fresh = new_id(&a);

    assert_eq!(new_id(&b), fresh);
    wait_status(&client, chat, fresh, CommandStatus::Completed).await;
    assert_eq!(
        command_status(&client, chat, original).await,
        CommandStatus::Failed
    );
    assert_eq!(adapter.starts().len(), 2);
}

#[tokio::test]
async fn attachments_move_to_the_new_command_without_a_client_claim() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    adapter.push_script(Script::new().step(Step::CrashBeforeOutput));

    let image = upload(&client, chat, "shot.png", "image", "image/png", PNG).await;
    let original = CommandId::new_v7();
    let mut body = queue_next(original, "look");

    body["attachments"] = json!([image]);

    let path = format!("/v1/conversations/{chat}/commands");

    assert_eq!(client.post(&path, &body).await.status, 201);
    wait_status(&client, chat, original, CommandStatus::DispatchUnknown).await;

    let fresh = new_id(&send_again(&client, original).await);

    wait_status(&client, chat, fresh, CommandStatus::Completed).await;

    let start = adapter.starts().pop().unwrap();
    let shown = support::flow::page(&client, chat)
        .await
        .blocks
        .iter()
        .find_map(|block| match &block.kind {
            BlockKind::UserText { attachments, .. } if block.command_id == Some(fresh) => {
                Some(attachments.len())
            }
            _ => None,
        });

    assert_eq!(start.images.len(), 1, "the agent got the file");
    assert_eq!(shown, Some(1), "the new message shows the file");
}

#[tokio::test]
async fn send_again_refuses_unknown_ids_and_commands_that_did_not_fail() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let done = send_new(&client, chat, "fine").await;

    wait_status(&client, chat, done, CommandStatus::Completed).await;

    assert_eq!(send_again(&client, CommandId::new_v7()).await.0, 404);
    assert_eq!(send_again(&client, done).await.0, 400);
}

#[tokio::test]
async fn an_abandoned_id_is_refused_for_good_and_creates_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let late = CommandId::new_v7();
    let path = format!("/v1/conversations/{chat}/commands/{late}/abandon");
    let before = head(&client).await;

    assert_eq!(
        client.post(&path, &json!({})).await.value(),
        json!({ "outcome": "abandoned" })
    );
    assert_eq!(
        client.post(&path, &json!({})).await.value(),
        json!({ "outcome": "abandoned" }),
        "abandon repeats"
    );

    let refused = support::flow::send(&client, chat, late, "too late").await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(head(&client).await, before, "no event for the refused id");
    assert!(adapter.starts().is_empty(), "no run");
}

#[tokio::test]
async fn abandoning_an_existing_command_reports_its_status_and_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, unknown) = unknown_command(&adapter, &client).await;
    let path = format!("/v1/conversations/{chat}/commands/{unknown}/abandon");
    let before = head(&client).await;
    let reply = client.post(&path, &json!({})).await.value();

    assert_eq!(
        reply,
        json!({ "outcome": "exists", "status": "dispatch_unknown" })
    );
    assert_eq!(head(&client).await, before);
    assert_eq!(
        support::flow::send(&client, chat, unknown, "unclear")
            .await
            .status,
        200
    );
}
