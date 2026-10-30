#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use serde_json::json;

use support::flow::create_conversation;
use support::schedule::{chat_target, create_task, every_body, move_clock, task, wait_state};
use support::server::TestServer;

const TASK: &str = "01920000-0000-7000-8000-00000000d001";

fn started() -> (tempfile::TempDir, TestServer, std::sync::Arc<Barriers>) {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();
    let server = TestServer::start(dir.path(), adapter);

    (dir, server, barriers)
}

#[tokio::test]
async fn an_edit_from_a_stale_version_is_refused_for_the_second_device() {
    let (_dir, server, _) = started();
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;

    let mut edit = json!({
        "expected_version": 1,
        "name": "Renamed",
        "prompt": "check the build",
        "schedule": { "kind": "every", "minutes": 30 },
        "time_zone": "UTC",
        "target": chat_target(chat),
        "catch_up_minutes": 60,
        "limit_guard_percent": 95,
    });
    let path = format!("/v1/schedule/tasks/{TASK}/update");
    let first = client.post(&path, &edit).await;

    assert_eq!(first.status, 200, "{}", first.body);
    assert_eq!(first.value()["task"]["version"], 2);

    edit["name"] = json!("From the phone");

    let stale = client.post(&path, &edit).await;

    assert_eq!(stale.status, 409);
    assert_eq!(stale.value()["error"], "settings_conflict");
}

#[tokio::test]
async fn pausing_stops_the_timer_and_resuming_sets_a_new_due_time() {
    let (_dir, server, _) = started();
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;

    let path = format!("/v1/schedule/tasks/{TASK}/enabled");
    let paused = client
        .post(&path, &json!({ "expected_version": 1, "enabled": false }))
        .await;

    assert_eq!(paused.status, 200, "{}", paused.body);
    assert!(task(&client, TASK).await["next_due_at"].is_null());

    let resumed = client
        .post(&path, &json!({ "expected_version": 2, "enabled": true }))
        .await;

    assert_eq!(resumed.value()["task"]["enabled"], true);
    assert!(resumed.value()["task"]["next_due_at"].is_string());
}

#[tokio::test]
async fn deleting_a_task_leaves_the_chat_its_past_run_made() {
    let (_dir, server, barriers) = started();
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    move_clock(&barriers, 15 * 60 + 1);
    wait_state(&client, TASK, "done").await;

    let deleted = client
        .post(&format!("/v1/schedule/tasks/{TASK}/delete"), &json!({}))
        .await;

    assert_eq!(deleted.status, 200);
    assert_eq!(
        client.get("/v1/schedule/tasks").await.value()["tasks"],
        json!([])
    );

    let chats = client.get("/v1/conversations").await.value();

    assert!(
        chats["conversations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["conversation_id"] == chat.to_string())
    );
}
