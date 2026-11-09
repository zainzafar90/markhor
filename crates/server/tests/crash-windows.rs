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
use support::recovery::database;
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
async fn crash_after_claim_before_spawn_is_not_started_and_never_resent() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;

    barriers.arm(Point::AfterClaim);

    let claimed = send_new(&client, conversation, "claimed").await;

    reached(&barriers, Point::AfterClaim).await;
    server.crash();

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    assert_eq!(
        command_status(&client, conversation, claimed).await,
        CommandStatus::Failed
    );

    let events = journal(&client).await;

    assert_eq!(for_command(&events, "run.dispatch_unknown", claimed), 0);
    assert_eq!(for_command(&events, "run.ended", claimed), 1);
    assert_eq!(adapter.starts().len(), 0, "nothing resent after reopen");
    server.stop();
}

#[tokio::test]
async fn a_run_without_an_identity_after_its_spawn_attempt_stays_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let conversation = create_conversation(&client).await;

    barriers.arm(Point::AfterCeilingCheck);

    let claimed = send_new(&client, conversation, "attempted").await;

    reached(&barriers, Point::AfterCeilingCheck).await;
    server.crash();

    let attempts: i64 = database(dir.path())
        .query_row("SELECT COUNT(*) FROM run_spawns", [], |row| row.get(0))
        .unwrap();

    assert_eq!(attempts, 1, "the attempt is durable before the spawn");

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    assert_eq!(
        command_status(&server.client(), conversation, claimed).await,
        CommandStatus::DispatchUnknown
    );
    server.stop();
}

#[tokio::test]
async fn a_finished_run_leaves_no_spawn_attempt() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "quick").await;

    wait_status(&client, conversation, command, CommandStatus::Completed).await;
    server.stop();

    let attempts: i64 = database(dir.path())
        .query_row("SELECT COUNT(*) FROM run_spawns", [], |row| row.get(0))
        .unwrap();

    assert_eq!(attempts, 0);
}

#[tokio::test]
async fn crash_after_the_spawn_attempt_is_unknown_and_never_resent() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;

    barriers.arm(Point::AfterCeilingCheck);

    let claimed = send_new(&client, conversation, "claimed").await;

    reached(&barriers, Point::AfterCeilingCheck).await;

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
