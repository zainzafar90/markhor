#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script, Step};
use markhor_contract::command::CommandStatus;
use serde_json::json;

use support::auto_resume::{
    CONTINUE, armed, limit_after, limit_until, limited_auto_chat, set_auto_resume, task_count,
};
use support::control::{reached, starts_of};
use support::flow::{create_conversation, page, send_new, wait_status};
use support::schedule::{move_clock, now_unix, wait_state};
use support::schedule_resume::HOUR;
use support::server::TestServer;

#[tokio::test]
async fn a_message_sent_after_arming_skips_the_resume() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, adapter, chat) = limited_auto_chat(dir.path(), &barriers).await;
    let client = server.client();
    let task_id = armed(&client, chat).await.unwrap();

    support::control::resume(&client, chat).await;

    let mine = send_new(&client, chat, "I'll do it myself").await;

    wait_status(&client, chat, mine, CommandStatus::Completed).await;
    move_clock(&barriers, HOUR + 120);

    let skipped = wait_state(&client, &task_id, "skipped").await;

    assert_eq!(skipped["reason"], "chat moved on");
    assert_eq!(starts_of(&adapter, CONTINUE), 0);
    server.stop();
}

#[tokio::test]
async fn an_archived_chat_is_never_resumed() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, adapter, chat) = limited_auto_chat(dir.path(), &barriers).await;
    let client = server.client();
    let task_id = armed(&client, chat).await.unwrap();
    let archived = client
        .post(&format!("/v1/conversations/{chat}/archive"), &json!({}))
        .await;

    assert_eq!(archived.status, 200, "{}", archived.body);
    move_clock(&barriers, HOUR + 120);

    let skipped = wait_state(&client, &task_id, "skipped").await;

    assert_eq!(skipped["reason"], "chat gone");
    assert_eq!(starts_of(&adapter, CONTINUE), 0);
    server.stop();
}

#[tokio::test]
async fn a_message_queued_during_the_failed_turn_stops_arming() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let held = Script::new()
        .session()
        .step(Step::Barrier(Point::MidStream));

    adapter.push_script(limit_after(held, now_unix(&barriers) + HOUR));

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;

    set_auto_resume(&client, chat, true).await;
    barriers.arm(Point::MidStream);

    let first = send_new(&client, chat, "big job").await;

    reached(&barriers, Point::MidStream).await;
    send_new(&client, chat, "and then this").await;
    barriers.release(Point::MidStream);
    wait_status(&client, chat, first, CommandStatus::Failed).await;

    assert!(armed(&client, chat).await.is_none());
    assert_eq!(task_count(&client).await, 0);
    server.stop();
}

#[tokio::test]
async fn cancelling_an_armed_resume_keeps_the_chat_opted_in_but_sends_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, adapter, chat) = limited_auto_chat(dir.path(), &barriers).await;
    let client = server.client();
    let task_id = armed(&client, chat).await.unwrap();
    let deleted = client
        .post(&format!("/v1/schedule/tasks/{task_id}/remove"), &json!({}))
        .await;

    assert!(deleted.status < 300, "{}", deleted.body);
    assert!(armed(&client, chat).await.is_none());
    move_clock(&barriers, HOUR + 120);
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(starts_of(&adapter, CONTINUE), 0);
    server.stop();
}

#[tokio::test]
async fn a_resume_that_hits_the_limit_again_rearms_three_times_then_leaves_a_notice() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let start = now_unix(&barriers);
    let adapter = FakeAdapter::new(barriers.clone());

    for hours in [1, 3, 5, 7] {
        adapter.push_script(limit_until(start + hours * HOUR));
    }

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    set_auto_resume(&client, chat, true).await;
    send_new(&client, chat, "big job").await;

    for _ in 0..3 {
        let task_id = wait_armed(&client, chat).await;

        move_clock(&barriers, 2 * HOUR);
        wait_state(&client, &task_id, "failed").await;
    }

    let notice = wait_notice(&client, chat).await;

    assert!(notice.contains("stopped after 3 tries"), "{notice}");
    assert!(armed(&client, chat).await.is_none());
    assert_eq!(starts_of(&adapter, CONTINUE), 3);
    assert_eq!(task_count(&client).await, 3);
    server.stop();
}

async fn wait_armed(
    client: &support::client::Client,
    chat: markhor_contract::ids::ConversationId,
) -> String {
    let deadline = std::time::Instant::now() + support::flow::WAIT;

    loop {
        if let Some(task_id) = armed(client, chat).await {
            return task_id;
        }

        assert!(std::time::Instant::now() < deadline, "never armed");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}

async fn wait_notice(
    client: &support::client::Client,
    chat: markhor_contract::ids::ConversationId,
) -> String {
    let deadline = std::time::Instant::now() + support::flow::WAIT;

    loop {
        let blocks = serde_json::to_string(&page(client, chat).await.blocks).unwrap();

        if blocks.contains("Auto-resume stopped") {
            return blocks;
        }

        assert!(std::time::Instant::now() < deadline, "no notice: {blocks}");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}
