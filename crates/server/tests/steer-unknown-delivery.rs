#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use support::binary::{markhor_cli, text};
use support::control::{resolve, resume};
use support::flow::{
    command_status, create_conversation, for_command, journal, send_new, wait_status,
};
use support::server::TestServer;
use support::steer::{started_run, steer};

#[tokio::test]
async fn an_unknown_run_does_not_make_an_unconfirmed_steer_executable_again() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let script = Script::new()
        .session()
        .barrier(Point::MidStream)
        .end(TurnEndStatus::Unknown, None);

    adapter.push_script(script);
    adapter.barriers().arm(Point::MidStream);
    adapter.hold_steers(true);

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let first = send_new(&client, chat, "original").await;

    adapter.barriers().wait_reached(Point::MidStream).await;

    let run = started_run(&client, chat).await;
    let id = CommandId::new_v7();

    assert_eq!(steer(&client, chat, id, run, "uncertain").await.status, 201);
    adapter.barriers().release(Point::MidStream);
    wait_status(&client, chat, first, CommandStatus::DispatchUnknown).await;
    assert_eq!(
        command_status(&client, chat, id).await,
        CommandStatus::DispatchUnknown
    );

    let behind = send_new(&client, chat, "later").await;

    assert_eq!(resolve(&client, first, "mark_done").await.0, 200);
    assert_eq!(resolve(&client, id, "cancel").await.0, 200);
    wait_status(&client, chat, behind, CommandStatus::Completed).await;

    let events = journal(&client).await;

    assert_eq!(for_command(&events, "command.requeued", id), 0);
    assert_eq!(for_command(&events, "run.dispatch_unknown", id), 1);
    assert_eq!(adapter.starts().len(), 2);
    assert!(
        adapter
            .starts()
            .iter()
            .all(|start| start.text != "uncertain")
    );
}

#[tokio::test]
async fn recovering_the_original_run_does_not_resolve_a_steers_individual_delivery() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().hang());
    adapter.hold_steers(true);

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let first = send_new(&client, chat, "[fake:reconcile=completed:original answer]").await;
    let run = started_run(&client, chat).await;
    let id = CommandId::new_v7();

    assert_eq!(
        steer(&client, chat, id, run, "possibly taken").await.status,
        201
    );
    server.crash();

    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    wait_status(&client, chat, first, CommandStatus::Completed).await;
    assert_eq!(
        adapter.reconciles()[0].steers,
        [id],
        "recovery is told which steers the run was sent"
    );
    assert_eq!(
        command_status(&client, chat, id).await,
        CommandStatus::DispatchUnknown
    );
    assert_eq!(resume(&client, chat).await, 200);

    let behind = send_new(&client, chat, "later").await;

    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    assert_eq!(
        command_status(&client, chat, behind).await,
        CommandStatus::Queued
    );
    assert!(adapter.starts().is_empty());
    server.stop();

    let args: [&OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];
    let rebuilt = markhor_cli(&args).await;

    assert!(rebuilt.status.success(), "{}", text(&rebuilt.stderr));

    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    assert_eq!(
        command_status(&client, chat, id).await,
        CommandStatus::DispatchUnknown
    );
    assert_eq!(resolve(&client, id, "mark_done").await.0, 200);
    wait_status(&client, chat, behind, CommandStatus::Completed).await;
    assert_eq!(
        for_command(&journal(&client).await, "command.requeued", id),
        0
    );
    assert_eq!(adapter.starts().len(), 1);
}
