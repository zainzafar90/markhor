#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use serde_json::json;

use support::flow::create_conversation;
use support::schedule::{
    chat_target, create_task, every_body, local_minute, move_clock, now_unix, runs, task,
    wait_runs, wait_state,
};
use support::server::TestServer;

const TASK: &str = "01920000-0000-7000-8000-00000000d001";
const STEP: i64 = 15 * 60;

fn morning_body(
    task_id: &str,
    chat: impl std::fmt::Display,
    barriers: &Barriers,
) -> serde_json::Value {
    let time = &local_minute(now_unix(barriers) + 600)[11..16];

    json!({
        "task_id": task_id,
        "name": "Morning",
        "prompt": "good morning",
        "schedule": { "kind": "at_time", "time": time, "weekdays": [] },
        "time_zone": "UTC",
        "target": chat_target(chat),
        "enabled": true,
    })
}

#[tokio::test]
async fn a_crash_after_the_claim_never_sends_the_run_and_boot_marks_it_failed() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let first = FakeAdapter::new(barriers.clone());

    barriers.arm(Point::AfterScheduleClaim);

    let server = TestServer::start(dir.path(), first.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    move_clock(&barriers, STEP + 1);
    support::control::reached(&barriers, Point::AfterScheduleClaim).await;
    server.crash();

    let second = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), second.clone());
    let client = server.client();
    let failed = wait_state(&client, TASK, "failed").await;

    assert_eq!(failed["reason"], "server restarted");
    assert_eq!(runs(&client, TASK).await.len(), 1);
    assert!(first.starts().is_empty() && second.starts().is_empty());
}

#[tokio::test]
async fn a_restart_does_not_fire_a_due_time_that_already_ran() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    move_clock(&barriers, STEP + 1);
    wait_state(&client, TASK, "done").await;
    server.stop();

    let again = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), again.clone());
    let client = server.client();

    assert!(task(&client, TASK).await["next_due_at"].is_string());
    move_clock(&barriers, STEP);
    wait_runs(&client, TASK, 2).await;
    wait_state(&client, TASK, "done").await;

    assert_eq!(runs(&client, TASK).await.len(), 2);
    assert_eq!(again.starts().len(), 1, "only the new due time sent");
    server.stop();
}

#[tokio::test]
async fn a_two_hour_gap_gives_one_missed_run_for_an_at_time_task() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &morning_body(TASK, chat, &barriers)).await;
    server.stop();
    move_clock(&barriers, 130 * 60);

    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let missed = wait_state(&client, TASK, "missed").await;

    assert!(missed["reason"].as_str().unwrap().starts_with("late by"));
    assert_eq!(runs(&client, TASK).await.len(), 1);
    assert!(adapter.starts().is_empty());
}

#[tokio::test]
async fn an_at_time_task_forty_minutes_late_still_runs_inside_its_catch_up() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &morning_body(TASK, chat, &barriers)).await;
    server.stop();
    move_clock(&barriers, 50 * 60);

    let again = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), again.clone());
    let client = server.client();

    wait_state(&client, TASK, "done").await;
    assert_eq!(again.starts().len(), 1);
    server.stop();
}

#[tokio::test]
async fn an_every_task_asleep_for_two_hours_runs_once_not_eight_times() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    server.stop();
    move_clock(&barriers, 2 * 3600 + 60);

    let again = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), again.clone());
    let client = server.client();

    wait_runs(&client, TASK, 1).await;
    wait_state(&client, TASK, "done").await;

    assert_eq!(runs(&client, TASK).await.len(), 1);
    assert_eq!(again.starts().len(), 1);
    server.stop();
}
