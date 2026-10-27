#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use zenro_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::command::CommandStatus;
use zenro_contract::run_end::EndReason;

use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::schedule::{chat_target, create_task, every_body, move_clock, task, wait_state};
use support::server::TestServer;

const TASK: &str = "01920000-0000-7000-8000-00000000d001";
const STEP: i64 = 15 * 60;

fn limits_json(used: f64, resets_at: &str) -> String {
    json!({
        "harness": "fake",
        "windows": [{ "id": "5h", "label": "5 hour", "used_fraction": used, "resets_at": resets_at }],
        "plan": null,
        "observed_at": "2026-10-26T08:00:00Z",
    })
    .to_string()
}

fn store_limits(dir: &std::path::Path, text: &str) {
    database(dir)
        .execute(
            "INSERT OR REPLACE INTO usage_limits (harness, limits) VALUES ('fake', ?1)",
            [text],
        )
        .unwrap();
}

#[tokio::test]
async fn a_limit_window_at_ninety_six_percent_skips_the_run_with_the_reason() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    server.stop();
    store_limits(dir.path(), &limits_json(0.96, "2999-01-01T00:00:00Z"));

    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    move_clock(&barriers, STEP + 1);

    let skipped = wait_state(&client, TASK, "skipped").await;

    assert_eq!(skipped["reason"], "limit nearly used");
    assert!(adapter.starts().is_empty());
    server.stop();
}

#[tokio::test]
async fn a_window_that_already_reset_does_not_block_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    server.stop();
    store_limits(dir.path(), &limits_json(0.99, "2001-01-01T00:00:00Z"));

    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();

    move_clock(&barriers, STEP + 1);
    wait_state(&client, TASK, "done").await;
    server.stop();
}

#[tokio::test]
async fn an_agent_that_last_ended_signed_out_gets_no_scheduled_run() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();

    adapter.push_script(
        Script::new()
            .session()
            .step(Step::Emit(AdapterEvent::EndReason(EndReason::SignedOut)))
            .end(TurnEndStatus::Failed, Some("please log in")),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let other = create_conversation(&client).await;
    let target = create_conversation(&client).await;
    let signed_out = send_new(&client, other, "hello").await;

    wait_status(&client, other, signed_out, CommandStatus::Failed).await;
    create_task(&client, &every_body(TASK, chat_target(target), 15)).await;
    move_clock(&barriers, STEP + 1);

    let skipped = wait_state(&client, TASK, "skipped").await;

    assert_eq!(skipped["reason"], "signed out");
    assert_eq!(adapter.starts().len(), 1);
}

#[tokio::test]
async fn a_chat_raised_to_full_access_gets_no_unattended_run() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let raised = client
        .post(
            &format!("/v1/conversations/{chat}/settings"),
            &json!({ "permission_mode": "full_access" }),
        )
        .await;

    assert_eq!(raised.status, 200, "{}", raised.body);
    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    move_clock(&barriers, STEP + 1);

    let skipped = wait_state(&client, TASK, "skipped").await;

    assert_eq!(skipped["reason"], "chat is in full access");
    assert!(adapter.starts().is_empty());
}

#[tokio::test]
async fn an_archived_target_chat_skips_the_run_and_pauses_the_task() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    client
        .post(&format!("/v1/conversations/{chat}/archive"), &json!({}))
        .await;
    move_clock(&barriers, STEP + 1);

    let skipped = wait_state(&client, TASK, "skipped").await;
    let listed = task(&client, TASK).await;

    assert_eq!(skipped["reason"], "chat gone");
    assert_eq!(listed["enabled"], false);
    assert_eq!(listed["paused_reason"], "chat gone");
    assert!(listed["next_due_at"].is_null());
}

#[tokio::test]
async fn a_paused_queue_holds_the_scheduled_command_instead_of_running_it() {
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

    let queued = wait_state(&client, TASK, "queued").await;

    assert!(queued["command_id"].is_string());
    assert_eq!(adapter.starts().len(), 1, "the pause holds it");

    support::control::resume(&client, chat).await;
    wait_state(&client, TASK, "done").await;
    assert_eq!(adapter.starts().len(), 2);
}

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
