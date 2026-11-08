#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;

use support::flow::{create_conversation, journal, of_type, page, send_new, wait_status};
use support::server::TestServer;

#[tokio::test]
async fn a_stored_run_status_carries_the_times_the_worked_for_timer_needs() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "hello").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    let times = page(&client, chat)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::RunStatus {
                started_at,
                ended_at,
                ..
            } => Some((started_at, ended_at)),
            _ => None,
        })
        .unwrap();
    let events = journal(&client).await;
    let at = |kind: &str| serde_json::to_value(of_type(&events, kind)[0]).unwrap()["at"].clone();

    assert_eq!(
        times.0.map(serde_json::Value::String),
        Some(at("run.started"))
    );
    assert_eq!(
        times.1.map(serde_json::Value::String),
        Some(at("run.ended"))
    );
    server.stop();
}
