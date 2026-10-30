#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use serde_json::json;

use support::flow::{create_conversation, send_new, wait_status};
use support::schedule::{chat_target, create_task, every_body, move_clock, wait_state};
use support::server::TestServer;

const TASK: &str = "01920000-0000-7000-8000-00000000d001";
const STEP: i64 = 15 * 60;

#[tokio::test]
async fn a_queued_scheduled_run_does_not_start_after_its_chat_is_raised_to_full_access() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();

    adapter.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("boom")),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let failed = send_new(&client, chat, "fails").await;

    wait_status(&client, chat, failed, CommandStatus::Failed).await;
    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    move_clock(&barriers, STEP + 1);
    wait_state(&client, TASK, "queued").await;

    let raised = client
        .post(
            &format!("/v1/conversations/{chat}/settings"),
            &json!({ "permission_mode": "full_access" }),
        )
        .await;

    assert_eq!(raised.status, 200, "{}", raised.body);
    support::control::resume(&client, chat).await;
    wait_state(&client, TASK, "failed").await;
    assert_eq!(
        adapter.starts().len(),
        1,
        "it ran in full access, unattended"
    );
}
