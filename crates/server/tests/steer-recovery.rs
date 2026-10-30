#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;
use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, RunId};

use support::attachment::{PNG, upload};
use support::binary::{markhor_cli, text};
use support::flow::{
    command_status, create_conversation, for_command, journal, send_new, wait_status,
};
use support::recovery::database;
use support::server::TestServer;
use support::snapshot::snapshot;
use support::steer::{started_run, steer};

const TAMPER: &str = "
DELETE FROM block_search;
DELETE FROM blocks;
UPDATE command_states SET status = 'queued', run_id = NULL, resolution = NULL;
UPDATE conversations SET next_ordinal = 1, next_queue_position = 1;
";

#[tokio::test]
async fn a_steer_before_the_turn_has_started_is_refused_with_run_mismatch() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.barriers().arm(Point::AfterClaim);

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    send_new(&client, chat, "starting").await;
    adapter.barriers().wait_reached(Point::AfterClaim).await;

    let run_id: String = database(dir.path())
        .query_row(
            "SELECT run_id FROM command_states WHERE status = 'dispatching'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let run = RunId(run_id.parse().unwrap());
    let refused = steer(&client, chat, CommandId::new_v7(), run, "too early").await;

    assert_eq!(refused.value()["error"], "run_mismatch", "{}", refused.body);
    adapter.barriers().release(Point::AfterClaim);
}

#[tokio::test]
async fn a_steer_stored_before_a_crash_stays_unknown_and_is_never_requeued() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().hang());
    adapter.hold_steers(true);

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    send_new(&client, chat, "long job").await;

    let run = started_run(&client, chat).await;
    let id = CommandId::new_v7();

    assert_eq!(steer(&client, chat, id, run, "keep me").await.status, 201);
    server.crash();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();

    wait_status(&client, chat, id, CommandStatus::DispatchUnknown).await;

    let events = journal(&client).await;

    assert_eq!(for_command(&events, "command.requeued", id), 0);
    assert_eq!(for_command(&events, "run.dispatch_unknown", id), 1);
    assert_eq!(
        command_status(&client, chat, id).await,
        CommandStatus::DispatchUnknown
    );
}

async fn rebuild(dir: &Path) -> (bool, String) {
    let args: [&OsStr; 3] = ["rebuild".as_ref(), "--data-dir".as_ref(), dir.as_ref()];
    let output = markhor_cli(&args).await;

    (output.status.success(), text(&output.stderr))
}

#[tokio::test]
async fn delivered_missed_steers_and_attachments_rebuild_to_the_same_pages() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let paused = Script::new()
        .session()
        .text("before ")
        .barrier(Point::MidStream)
        .text("after")
        .completed();

    adapter.push_script(paused);
    adapter.barriers().arm(Point::MidStream);

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let first = send_new(&client, chat, "first").await;

    adapter.barriers().wait_reached(Point::MidStream).await;

    let run = started_run(&client, chat).await;
    let taken = CommandId::new_v7();
    let missed = CommandId::new_v7();

    steer(&client, chat, taken, run, "taken").await;
    wait_status(&client, chat, taken, CommandStatus::Delivered).await;
    adapter.hold_steers(true);
    steer(&client, chat, missed, run, "missed").await;
    adapter.barriers().release(Point::MidStream);
    wait_status(&client, chat, first, CommandStatus::Completed).await;
    wait_status(&client, chat, missed, CommandStatus::Completed).await;

    let image = upload(&client, chat, "shot.png", "image", "image/png", PNG).await;
    let pictured = CommandId::new_v7();
    let mut body = support::flow::queue_next(pictured, "");

    body["attachments"] = serde_json::json!([image]);
    assert_eq!(
        client
            .post(&format!("/v1/conversations/{chat}/commands"), &body)
            .await
            .status,
        201
    );

    wait_status(&client, chat, pictured, CommandStatus::Completed).await;

    let before = snapshot(&client, dir.path(), &["taken"]).await;

    server.stop();
    database(dir.path()).execute_batch(TAMPER).unwrap();

    let (rebuilt, why) = rebuild(dir.path()).await;

    assert!(rebuilt, "{why}");

    let server = TestServer::start(dir.path(), adapter);
    let after = snapshot(&server.client(), dir.path(), &["taken"]).await;

    assert_eq!(after, before);
}
