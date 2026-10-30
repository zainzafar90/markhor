#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::command::CommandStatus;
use serde_json::json;

use support::control::{reached, starts_of};
use support::flow::{
    command_status, create_conversation, for_command, journal, send_new, wait_status,
};
use support::server::TestServer;

#[tokio::test]
async fn crash_before_claim_loses_nothing_and_runs_once_after_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;

    barriers.arm(Point::BeforeClaim);

    let command = send_new(&client, conversation, "before claim").await;

    reached(&barriers, Point::BeforeClaim).await;
    server.crash();

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    let events = journal(&client).await;

    assert_eq!(starts_of(&adapter, "before claim"), 1);
    assert_eq!(for_command(&events, "command.accepted", command), 1);
    assert_eq!(for_command(&events, "run.dispatch_unknown", command), 0);
}

#[tokio::test]
async fn crash_after_claim_before_start_is_unknown_and_never_resent() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;

    barriers.arm(Point::AfterClaim);

    let claimed = send_new(&client, conversation, "claimed").await;

    reached(&barriers, Point::AfterClaim).await;

    let behind = send_new(&client, conversation, "behind").await;

    server.crash();

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    assert_eq!(
        command_status(&client, conversation, claimed).await,
        CommandStatus::DispatchUnknown
    );
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(
        command_status(&client, conversation, behind).await,
        CommandStatus::Queued
    );
    assert_eq!(adapter.starts().len(), 0, "nothing resent after reopen");

    let resolve = client
        .post(
            &format!("/v1/commands/{claimed}/resolve"),
            &json!({ "action": "mark_done" }),
        )
        .await;

    assert_eq!(resolve.status, 200);
    wait_status(&client, conversation, behind, CommandStatus::Completed).await;

    let events = journal(&client).await;

    assert_eq!(for_command(&events, "run.dispatch_unknown", claimed), 1);
    assert_eq!(for_command(&events, "run.started", claimed), 0);
    assert_eq!(starts_of(&adapter, "claimed"), 0);
    assert_eq!(starts_of(&adapter, "behind"), 1);
}
