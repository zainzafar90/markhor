#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;

use support::auto_resume::{
    CONTINUE, armed, limit_until, limited_auto_chat, set_auto_resume, task_count,
};
use support::control::starts_of;
use support::flow::{create_conversation, send_new, wait_status};
use support::schedule::{move_clock, now_unix, runs, task, wait_state};
use support::schedule_resume::{HOUR, offer};
use support::server::TestServer;

#[tokio::test]
async fn an_opted_in_chat_arms_at_a_limit_end_and_resumes_once_at_reset() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, adapter, chat) = limited_auto_chat(dir.path(), &barriers).await;
    let client = server.client();
    let task_id = armed(&client, chat).await.expect("armed at the limit end");
    let found = offer(&client, chat).await;

    assert!(found["armed"]["resumes_at"].is_string(), "{found}");
    assert_eq!(task(&client, &task_id).await["prompt"], CONTINUE);
    move_clock(&barriers, HOUR + 120);

    let done = wait_state(&client, &task_id, "done").await;

    assert_eq!(done["conversation_id"], chat.to_string());
    assert_eq!(starts_of(&adapter, CONTINUE), 1);
    assert_eq!(task(&client, &task_id).await["enabled"], false);
    server.stop();
}

#[tokio::test]
async fn a_chat_that_did_not_opt_in_is_offered_a_resume_but_never_armed() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());

    adapter.push_script(limit_until(now_unix(&barriers) + HOUR));

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "big job").await;

    wait_status(&client, chat, command, CommandStatus::Failed).await;

    let found = offer(&client, chat).await;

    assert!(found["resets_at"].is_string(), "{found}");
    assert!(found.get("armed").is_none(), "{found}");
    assert_eq!(task_count(&client).await, 0);
    server.stop();
}

#[tokio::test]
async fn turning_it_on_after_the_failure_arms_and_turning_it_off_disarms() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());

    adapter.push_script(limit_until(now_unix(&barriers) + HOUR));

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "big job").await;

    wait_status(&client, chat, command, CommandStatus::Failed).await;

    let on = set_auto_resume(&client, chat, true).await;

    assert_eq!(on["marks"]["auto_resume"], true);
    assert!(armed(&client, chat).await.is_some());

    let off = set_auto_resume(&client, chat, false).await;

    assert!(off["marks"].get("auto_resume").is_none(), "{off}");
    assert!(armed(&client, chat).await.is_none());
    assert_eq!(task_count(&client).await, 0);
    move_clock(&barriers, HOUR + 120);
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(starts_of(&adapter, CONTINUE), 0);
    server.stop();
}

#[tokio::test]
async fn an_armed_resume_survives_a_restart_before_it_is_due() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, _, chat) = limited_auto_chat(dir.path(), &barriers).await;
    let task_id = armed(&server.client(), chat).await.unwrap();

    server.stop();

    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    move_clock(&barriers, HOUR + 120);
    wait_state(&client, &task_id, "done").await;

    assert_eq!(starts_of(&adapter, CONTINUE), 1);
    server.stop();
}

#[tokio::test]
async fn a_resume_due_while_the_server_was_down_runs_once_and_never_again() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, _, chat) = limited_auto_chat(dir.path(), &barriers).await;
    let task_id = armed(&server.client(), chat).await.unwrap();

    server.stop();
    move_clock(&barriers, 3 * HOUR);

    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());

    wait_state(&server.client(), &task_id, "done").await;
    assert_eq!(starts_of(&adapter, CONTINUE), 1);
    server.stop();

    let again = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), again.clone());
    let client = server.client();

    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(runs(&client, &task_id).await.len(), 1);
    assert_eq!(starts_of(&again, CONTINUE), 0);
    server.stop();
}

#[tokio::test]
async fn a_resume_more_than_a_day_late_is_missed_not_sent() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, _, chat) = limited_auto_chat(dir.path(), &barriers).await;
    let task_id = armed(&server.client(), chat).await.unwrap();

    server.stop();
    move_clock(&barriers, 26 * HOUR);

    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());

    wait_state(&server.client(), &task_id, "missed").await;
    assert_eq!(starts_of(&adapter, CONTINUE), 0);
    server.stop();
}
