#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;
use serde_json::json;

use support::flow::{create_conversation, journal, of_type, page, send_new, wait_status};
use support::server::TestServer;

#[tokio::test]
async fn running_chat_page_carries_the_run_start_time_from_the_journal() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().text("working").hang());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "long task").await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;

    let run_id = adapter.starts()[0].run_id;
    let active = page(&client, conversation).await.active_run.unwrap();
    let events = journal(&client).await;
    let started = of_type(&events, "run.started");

    assert_eq!(active.run_id, run_id);
    assert_eq!(started.len(), 1);
    assert_eq!(active.started_at, started[0].at);

    let path = format!("/v1/conversations/{conversation}/commands");
    let interrupt = json!({
        "command_id": CommandId::new_v7(),
        "kind": "interrupt",
        "text": "",
        "settings": { "model": null },
        "expected_run_id": run_id,
    });

    assert_eq!(client.post(&path, &interrupt).await.status, 201);
    wait_status(&client, conversation, command, CommandStatus::Interrupted).await;
    assert!(page(&client, conversation).await.active_run.is_none());
}

#[tokio::test]
async fn idle_chat_page_has_no_active_run() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().text("done").completed());

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "quick").await;

    wait_status(&client, conversation, command, CommandStatus::Completed).await;
    assert!(page(&client, conversation).await.active_run.is_none());
}
