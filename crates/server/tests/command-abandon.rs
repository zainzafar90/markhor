#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::json;

use support::client::Client;
use support::flow::{create_conversation, head, send_new, wait_status};
use support::server::TestServer;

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
