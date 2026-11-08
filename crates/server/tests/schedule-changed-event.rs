#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::event::{Event, EventEnvelope};
use serde_json::json;

use support::client::Client;
use support::flow::{create_conversation, journal};
use support::schedule::{chat_target, create_task, every_body, move_clock, wait_state};
use support::server::TestServer;

const TASK: &str = "01920000-0000-7000-8000-00000000d001";

fn changes(events: &[EventEnvelope]) -> Vec<&EventEnvelope> {
    events
        .iter()
        .filter(|envelope| matches!(envelope.event, Event::ScheduleChanged {}))
        .collect()
}

async fn change_count(client: &Client) -> usize {
    changes(&journal(client).await).len()
}

#[tokio::test]
async fn each_schedule_write_journals_one_conversation_free_change() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;

    assert_eq!(change_count(&client).await, 0);

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;

    assert_eq!(change_count(&client).await, 1);

    let paused = client
        .post(
            &format!("/v1/schedule/tasks/{TASK}/enabled"),
            &json!({ "expected_version": 1, "enabled": false }),
        )
        .await;

    assert_eq!(paused.status, 200, "{}", paused.body);
    assert_eq!(change_count(&client).await, 2);

    let events = journal(&client).await;

    assert!(
        changes(&events)
            .iter()
            .all(|envelope| envelope.conversation_id.is_none())
    );
}

#[tokio::test]
async fn reading_the_schedule_journals_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;

    let before = change_count(&client).await;

    client.get("/v1/schedule/tasks").await;
    client
        .get(&format!("/v1/schedule/tasks/{TASK}/runs"))
        .await;

    assert_eq!(change_count(&client).await, before);
}

#[tokio::test]
async fn a_timer_fire_and_its_settling_are_journaled_without_a_request() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();
    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;

    let created = change_count(&client).await;

    move_clock(&barriers, 15 * 60 + 1);
    wait_state(&client, TASK, "done").await;

    assert!(change_count(&client).await > created);
}

#[tokio::test]
async fn deleting_a_task_is_journaled() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;

    let before = change_count(&client).await;
    let removed = client
        .post(&format!("/v1/schedule/tasks/{TASK}/remove"), &json!({}))
        .await;

    assert_eq!(removed.status, 200, "{}", removed.body);
    assert_eq!(change_count(&client).await, before + 1);
}
