#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId, RunId};
use serde_json::json;

use support::client::{Client, HttpReply};
use support::flow::{command_status, for_command, journal, send_new, wait_status};
use support::steer::{live_turn, steer};

async fn send_now(client: &Client, row: CommandId, run: RunId, text: &str) -> HttpReply {
    let body = json!({ "expected_run_id": run, "text": text });

    client
        .post(&format!("/v1/commands/{row}/steer"), &body)
        .await
}

async fn queued(client: &Client, chat: ConversationId, text: &str) -> CommandId {
    let row = send_new(client, chat, text).await;

    wait_status(client, chat, row, CommandStatus::Queued).await;

    row
}

#[tokio::test]
async fn send_now_turns_the_queued_row_into_one_steer_for_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let row = queued(&client, live.chat, "also check the docs").await;

    assert_eq!(
        send_now(&client, row, live.run, "also check the docs")
            .await
            .status,
        200
    );
    wait_status(&client, live.chat, row, CommandStatus::Delivered).await;
    assert_eq!(
        send_now(&client, row, live.run, "also check the docs")
            .await
            .status,
        200
    );

    live.adapter
        .barriers()
        .release(markhor_adapter_fake::Point::MidStream);
    wait_status(&client, live.chat, live.first, CommandStatus::Completed).await;

    let events = journal(&client).await;
    let steers = live.adapter.steers();

    assert_eq!(steers.len(), 1);
    assert_eq!(steers[0].command_id, row);
    assert_eq!(for_command(&events, "command.promoted", row), 1);
    assert_eq!(live.adapter.starts().len(), 1, "the row also ran as a turn");
}

#[tokio::test]
async fn send_now_for_another_run_changes_nothing_and_the_row_stays_queued() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let row = queued(&client, live.chat, "later").await;
    let reply = send_now(&client, row, RunId::new_v7(), "later").await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(
        command_status(&client, live.chat, row).await,
        CommandStatus::Queued
    );
    assert!(live.adapter.steers().is_empty());
}

#[tokio::test]
async fn send_now_from_the_edit_box_steers_the_edited_text() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let row = queued(&client, live.chat, "first draft").await;

    assert_eq!(
        send_now(&client, row, live.run, "second draft")
            .await
            .status,
        200
    );
    wait_status(&client, live.chat, row, CommandStatus::Delivered).await;

    let events = journal(&client).await;

    assert_eq!(live.adapter.steers()[0].text, "second draft");
    assert_eq!(for_command(&events, "command.edited", row), 1);
}

#[tokio::test]
async fn a_promoted_row_the_agent_missed_is_queued_again_once() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let row = queued(&client, live.chat, "missed").await;

    live.adapter.hold_steers(true);
    assert_eq!(send_now(&client, row, live.run, "missed").await.status, 200);
    wait_status(&client, live.chat, row, CommandStatus::Steering).await;
    live.adapter.hold_steers(false);
    live.adapter
        .barriers()
        .release(markhor_adapter_fake::Point::MidStream);
    wait_status(&client, live.chat, row, CommandStatus::Completed).await;

    let starts = live.adapter.starts();

    assert_eq!(starts.len(), 2);
    assert_eq!(starts[1].text, "missed");
    assert_eq!(
        for_command(&journal(&client).await, "command.requeued", row),
        1
    );
}

#[tokio::test]
async fn missed_steers_run_in_the_order_they_were_steered_not_the_order_they_were_queued() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let promoted = queued(&client, live.chat, "queued first").await;
    let composer = CommandId::new_v7();

    live.adapter.hold_steers(true);
    assert_eq!(
        steer(&client, live.chat, composer, live.run, "steered second")
            .await
            .status,
        201
    );
    assert_eq!(
        send_now(&client, promoted, live.run, "queued first")
            .await
            .status,
        200
    );
    wait_status(&client, live.chat, promoted, CommandStatus::Steering).await;
    live.adapter.hold_steers(false);
    live.adapter
        .barriers()
        .release(markhor_adapter_fake::Point::MidStream);
    wait_status(&client, live.chat, promoted, CommandStatus::Completed).await;

    let starts: Vec<String> = live
        .adapter
        .starts()
        .iter()
        .skip(1)
        .map(|start| start.text.clone())
        .collect();

    assert_eq!(starts, ["steered second", "queued first"]);
}

#[tokio::test]
async fn a_second_send_now_with_a_different_body_is_a_conflict_not_a_success() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let row = queued(&client, live.chat, "draft").await;

    assert_eq!(send_now(&client, row, live.run, "tab a").await.status, 200);
    wait_status(&client, live.chat, row, CommandStatus::Delivered).await;

    let other = send_now(&client, row, live.run, "tab b").await;

    assert_eq!(other.status, 409, "{}", other.body);
    assert!(other.body.contains("command_id_conflict"), "{}", other.body);
    assert_eq!(send_now(&client, row, live.run, "tab a").await.status, 200);
    assert_eq!(live.adapter.steers().len(), 1);
    assert_eq!(live.adapter.steers()[0].text, "tab a");
}
