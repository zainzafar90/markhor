#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::block::ConversationStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;
use serde_json::json;

use support::control::{queue_state, resume};
use support::flow::{command_status, create_conversation, head, send_new, wait_status};
use support::server::TestServer;

#[tokio::test]
async fn failed_run_pauses_until_resume_then_drains() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .text("partial")
            .end(TurnEndStatus::Failed, Some("boom")),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let failed = send_new(&client, conversation, "fails").await;

    wait_status(&client, conversation, failed, CommandStatus::Failed).await;

    let next = send_new(&client, conversation, "waits").await;

    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    assert_eq!(
        command_status(&client, conversation, next).await,
        CommandStatus::Queued
    );
    assert_eq!(
        queue_state(&client, conversation).await,
        (ConversationStatus::Paused, Some("run failed".to_owned()))
    );

    let before = head(&client).await;

    assert_eq!(resume(&client, conversation).await, 200);
    wait_status(&client, conversation, next, CommandStatus::Completed).await;
    assert!(head(&client).await > before);

    let idle_head = head(&client).await;

    assert_eq!(
        resume(&client, conversation).await,
        200,
        "resume when active is a no-op"
    );
    assert_eq!(head(&client).await, idle_head);
    assert_eq!(adapter.starts().len(), 2);
}

#[tokio::test]
async fn interrupt_stops_the_active_run_and_pauses() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().text("working").hang());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let running = send_new(&client, conversation, "long task").await;
    let next = send_new(&client, conversation, "after").await;

    wait_status(&client, conversation, running, CommandStatus::Running).await;

    let run_id = adapter.starts()[0].run_id;
    let interrupt = json!({
        "command_id": CommandId::new_v7(),
        "kind": "interrupt",
        "text": "",
        "settings": { "model": null },
        "expected_run_id": run_id,
    });
    let path = format!("/v1/conversations/{conversation}/commands");
    let reply = client.post(&path, &interrupt).await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(
        client.post(&path, &interrupt).await.status,
        200,
        "interrupt replays"
    );

    wait_status(&client, conversation, running, CommandStatus::Interrupted).await;
    assert_eq!(
        command_status(&client, conversation, next).await,
        CommandStatus::Queued
    );
    assert_eq!(
        queue_state(&client, conversation).await.1.as_deref(),
        Some("run interrupted")
    );

    let mut stale = interrupt.clone();

    stale["command_id"] = json!(CommandId::new_v7());
    assert_eq!(
        client.post(&path, &stale).await.status,
        409,
        "run is no longer active"
    );

    assert_eq!(resume(&client, conversation).await, 200);
    wait_status(&client, conversation, next, CommandStatus::Completed).await;
}
