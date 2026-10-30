#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;
use serde_json::json;

use support::control::{resolve, resume};
use support::flow::{create_conversation, for_command, journal, send_new, wait_status};
use support::server::TestServer;
use support::steer::{Live, started_run, steer};

async fn missed_steers(dir: &Path) -> (Live, [CommandId; 2]) {
    let adapter = FakeAdapter::new(Barriers::new());
    let script = Script::new()
        .session()
        .barrier(Point::MidStream)
        .end(TurnEndStatus::Failed, Some("pause after the turn"));

    adapter.push_script(script);
    adapter.barriers().arm(Point::MidStream);
    adapter.hold_steers(true);

    let server = TestServer::start(dir, adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let first = send_new(&client, chat, "original").await;

    adapter.barriers().wait_reached(Point::MidStream).await;

    let run = started_run(&client, chat).await;
    let ids = [CommandId::new_v7(), CommandId::new_v7()];

    for id in ids {
        assert_eq!(steer(&client, chat, id, run, "missed").await.status, 201);
    }

    adapter.barriers().release(Point::MidStream);
    wait_status(&client, chat, first, CommandStatus::Failed).await;

    for id in ids {
        wait_status(&client, chat, id, CommandStatus::Queued).await;
    }

    (
        Live {
            server,
            adapter,
            chat,
            first,
            run,
        },
        ids,
    )
}

#[tokio::test]
async fn requeued_steers_can_be_edited_moved_and_cancelled_without_changing_receipts() {
    let dir = tempfile::tempdir().unwrap();
    let (live, [one, two]) = missed_steers(dir.path()).await;
    let client = live.server.client();
    let edit = client
        .post(
            &format!("/v1/commands/{one}/edit"),
            &json!({"text": "edited"}),
        )
        .await;

    assert_eq!(edit.status, 200, "{}", edit.body);

    let moved = client
        .post(&format!("/v1/commands/{two}/move"), &json!({"before": one}))
        .await;

    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(resolve(&client, one, "cancel").await.0, 200);
    assert_eq!(resolve(&client, one, "cancel").await.0, 200);
    assert_eq!(resolve(&client, two, "cancel").await.0, 200);
    assert_eq!(resume(&client, live.chat).await, 200);

    let replay = steer(&client, live.chat, one, live.run, "missed").await;
    let events = journal(&client).await;

    assert_eq!(replay.status, 200, "{}", replay.body);
    assert_eq!(replay.value()["receipt"]["kind"], "steer");
    assert_eq!(replay.value()["status"], "cancelled");
    assert_eq!(for_command(&events, "command.resolved", one), 1);
    assert_eq!(live.adapter.starts().len(), 1);
}

#[tokio::test]
async fn a_requeued_steer_with_an_unknown_execution_accepts_normal_recovery_controls() {
    let dir = tempfile::tempdir().unwrap();
    let (live, [one, two]) = missed_steers(dir.path()).await;
    let client = live.server.client();

    assert_eq!(resolve(&client, two, "cancel").await.0, 200);
    live.adapter
        .push_script(Script::new().session().end(TurnEndStatus::Unknown, None));
    assert_eq!(resume(&client, live.chat).await, 200);
    wait_status(&client, live.chat, one, CommandStatus::DispatchUnknown).await;

    assert_eq!(resolve(&client, one, "mark_done").await.0, 200);
    assert_eq!(resolve(&client, one, "mark_done").await.0, 200);
    wait_status(&client, live.chat, one, CommandStatus::Completed).await;
    assert_eq!(live.adapter.starts().len(), 2);
}

#[tokio::test]
async fn an_unrequeued_steer_cannot_be_edited_moved_or_cancelled() {
    let dir = tempfile::tempdir().unwrap();
    let live = support::steer::live_turn(dir.path()).await;
    let client = live.server.client();
    let id = CommandId::new_v7();

    live.adapter.hold_steers(true);
    assert_eq!(
        steer(&client, live.chat, id, live.run, "waiting")
            .await
            .status,
        201
    );
    assert_eq!(resolve(&client, id, "cancel").await.0, 400);

    let edit = client
        .post(
            &format!("/v1/commands/{id}/edit"),
            &json!({"text": "changed"}),
        )
        .await;
    let moved = client
        .post(&format!("/v1/commands/{id}/move"), &json!({"before": null}))
        .await;

    assert_eq!(edit.status, 400);
    assert_eq!(moved.status, 400);
}
