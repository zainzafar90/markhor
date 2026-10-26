#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use zenro_adapter_fake::{Barriers, FakeAdapter};

use support::flow::create_conversation;
use support::schedule::{chat_target, create_task, every_body, local_minute, now_unix, task};
use support::server::TestServer;

const TASK: &str = "01920000-0000-7000-8000-00000000d001";

fn started() -> (tempfile::TempDir, TestServer, Arc<Barriers>) {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();
    let server = TestServer::start(dir.path(), adapter);

    (dir, server, barriers)
}

use std::sync::Arc;

async fn refused(body: Value) -> u16 {
    let (_dir, server, _) = started();
    let client = server.client();
    let chat = create_conversation(&client).await;
    let mut body = body;

    body["target"] = chat_target(chat);

    create_task(&client, &body).await.status
}

#[tokio::test]
async fn every_n_under_fifteen_minutes_is_refused() {
    assert_eq!(refused(every_body(TASK, json!(null), 14)).await, 400);
}

#[tokio::test]
async fn a_time_zone_the_database_does_not_know_is_refused() {
    let mut body = every_body(TASK, json!(null), 15);

    body["time_zone"] = json!("Mars/Olympus");

    assert_eq!(refused(body).await, 400);
}

#[tokio::test]
async fn a_once_time_that_has_already_passed_is_refused() {
    let (_dir, server, barriers) = started();
    let client = server.client();
    let chat = create_conversation(&client).await;
    let mut body = every_body(TASK, chat_target(chat), 15);

    body["schedule"] = json!({ "kind": "once", "at": local_minute(now_unix(&barriers) - 3600) });

    assert_eq!(create_task(&client, &body).await.status, 400);
}

#[tokio::test]
async fn a_name_with_a_control_character_and_a_nul_prompt_are_refused() {
    let mut named = every_body(TASK, json!(null), 15);
    let mut prompted = every_body(TASK, json!(null), 15);

    named["name"] = json!("bad\u{1b}[31m name");
    prompted["prompt"] = json!("a\u{0}b");

    assert_eq!(refused(named).await, 400);
    assert_eq!(refused(prompted).await, 400);
}

#[tokio::test]
async fn the_same_task_id_replays_and_a_different_body_under_it_conflicts() {
    let (_dir, server, _) = started();
    let client = server.client();
    let chat = create_conversation(&client).await;
    let body = every_body(TASK, chat_target(chat), 15);

    assert_eq!(create_task(&client, &body).await.status, 201);

    let again = create_task(&client, &body).await;

    assert_eq!(again.status, 200);
    assert_eq!(again.value()["replayed"], true);

    let mut other = body.clone();

    other["prompt"] = json!("something else");

    assert_eq!(create_task(&client, &other).await.status, 409);
}

#[tokio::test]
async fn a_twenty_first_enabled_task_is_refused_but_a_paused_one_is_saved() {
    let (_dir, server, _) = started();
    let client = server.client();
    let chat = create_conversation(&client).await;

    for index in 0..20 {
        let id = format!("01920000-0000-7000-8000-0000000d{index:04}");

        assert_eq!(
            create_task(&client, &every_body(&id, chat_target(chat), 15))
                .await
                .status,
            201
        );
    }

    let extra = "01920000-0000-7000-8000-0000000d9999";
    let mut body = every_body(extra, chat_target(chat), 15);

    assert_eq!(create_task(&client, &body).await.status, 400);

    body["enabled"] = json!(false);

    assert_eq!(create_task(&client, &body).await.status, 201);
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
    support::schedule::move_clock(&barriers, 15 * 60 + 1);
    support::schedule::wait_state(&client, TASK, "done").await;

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
