#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;

use support::flow::{create_conversation, send_new, wait_status};
use support::schedule::{move_clock, now_unix, task, wait_state};
use support::schedule_resume::{HOUR, full_window, limited_chat, offer, resume};
use support::server::TestServer;

const TASK: &str = "01920000-0000-7000-8000-00000000d003";

#[tokio::test]
async fn a_usage_limit_end_with_a_known_reset_offers_a_resume_that_fires_once() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, chat) = limited_chat(dir.path(), &barriers).await;
    let client = server.client();
    let found = offer(&client, chat).await;

    assert!(found["resets_at"].is_string(), "{found}");

    let made = resume(&client, chat, TASK, &found["run_id"]).await;

    assert_eq!(made.status, 201, "{}", made.body);
    assert_eq!(made.value()["task"]["schedule"]["kind"], "once");
    move_clock(&barriers, HOUR + 120);

    let done = wait_state(&client, TASK, "done").await;

    assert_eq!(done["conversation_id"], chat.to_string());
    assert_eq!(task(&client, TASK).await["enabled"], false);
    server.stop();
}

#[tokio::test]
async fn a_manual_send_to_the_chat_cancels_the_waiting_resume() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, chat) = limited_chat(dir.path(), &barriers).await;
    let client = server.client();
    let found = offer(&client, chat).await;

    resume(&client, chat, TASK, &found["run_id"]).await;
    send_new(&client, chat, "I'll do it myself").await;
    move_clock(&barriers, HOUR + 120);

    let skipped = wait_state(&client, TASK, "skipped").await;

    assert_eq!(skipped["reason"], "chat moved on");
    assert_eq!(task(&client, TASK).await["enabled"], false);
    server.stop();
}

#[tokio::test]
async fn there_is_no_offer_without_a_usage_limit_end_or_a_known_reset() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "fine").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    assert!(offer(&client, chat).await.is_null());
    server.stop();
}

#[tokio::test]
async fn a_resume_for_a_run_that_is_no_longer_the_last_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, chat) = limited_chat(dir.path(), &barriers).await;
    let client = server.client();
    let found = offer(&client, chat).await;

    support::control::resume(&client, chat).await;

    let later = send_new(&client, chat, "after").await;

    wait_status(&client, chat, later, CommandStatus::Completed).await;

    assert_eq!(
        resume(&client, chat, TASK, &found["run_id"]).await.status,
        409
    );
    server.stop();
}

#[tokio::test]
async fn a_waiting_resume_stays_offered_after_the_reset_passes() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, chat) = limited_chat(dir.path(), &barriers).await;
    let client = server.client();
    let found = offer(&client, chat).await;

    resume(&client, chat, TASK, &found["run_id"]).await;
    server.stop();
    full_window(dir.path(), now_unix(&barriers) - 10);

    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let again = offer(&server.client(), chat).await;

    assert_eq!(again["armed"]["task_id"], TASK, "{again}");
    server.stop();
}
