#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::TurnRequest;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;
use serde_json::Value;

use support::bookmark::{block_id, chat_with_turns};
use support::flow::{send_new, wait_status};
use support::rewind::{rewind, rewind_state, shown, undo, user_rows};
use support::server::TestServer;

fn started(adapter: &FakeAdapter) -> Vec<TurnRequest> {
    adapter.starts()
}

#[tokio::test]
async fn the_next_turn_forks_the_old_session_at_the_cut_and_the_cut_is_then_spent() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let expected = shown(&client, chat).await;
    let session = started(&adapter)[2].native_session_id.clone();

    rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(commands[1]),
        expected,
        None,
    )
    .await;

    let next = send_new(&client, chat, "after the cut").await;

    wait_status(&client, chat, next, CommandStatus::Completed).await;

    let forked = started(&adapter).pop().unwrap();
    let cut = forked.cut.unwrap();
    let dropped = started(&adapter)[1].run_id;

    assert!(forked.resume);
    assert_eq!(forked.native_session_id, session);
    assert_eq!(cut.drops_run, Some(dropped));
    assert_eq!(cut.keep_until, Some(format!("fake-cut:{dropped}")));
    assert!(!cut.single, "two turns dropped is not a single-turn cut");
    server.stop();
}

#[tokio::test]
async fn a_turn_after_the_cut_resumes_the_forked_session_without_a_cut() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let expected = shown(&client, chat).await;

    rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(commands[1]),
        expected,
        None,
    )
    .await;

    for text in ["after the cut", "and again"] {
        let next = send_new(&client, chat, text).await;

        wait_status(&client, chat, next, CommandStatus::Completed).await;
    }

    let runs = started(&adapter);
    let forked_id = runs[2].cut.as_ref().unwrap().new_session_id.clone();

    assert!(runs[3].cut.is_none());
    assert_eq!(runs[3].native_session_id, forked_id);
    server.stop();
}

#[tokio::test]
async fn rewinding_to_the_first_turn_starts_a_fresh_session() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let expected = shown(&client, chat).await;
    let old = started(&adapter)[1].native_session_id.clone();

    rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(commands[0]),
        expected,
        None,
    )
    .await;

    let next = send_new(&client, chat, "from scratch").await;

    wait_status(&client, chat, next, CommandStatus::Completed).await;

    let fresh = started(&adapter).pop().unwrap();

    assert!(!fresh.resume);
    assert!(fresh.cut.is_none());
    assert_ne!(fresh.native_session_id, old);
    server.stop();
}

#[tokio::test]
async fn undo_brings_the_turns_back_and_drops_the_cut_until_the_next_send() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let expected = shown(&client, chat).await;
    let id = CommandId::new_v7();

    rewind(&client, chat, id, &block_id(commands[1]), expected, None).await;

    let state = rewind_state(&client, chat).await;

    assert_eq!(state["rewind"]["undoable"], true);

    let undone = undo(&client, chat, &id.to_string()).await;

    assert_eq!(undone.status, 200, "{}", undone.body);
    assert!(user_rows(&client, chat).await.iter().all(|row| !row.1));
    assert_eq!(rewind_state(&client, chat).await["rewind"], Value::Null);

    let next = send_new(&client, chat, "continues as before").await;

    wait_status(&client, chat, next, CommandStatus::Completed).await;
    assert!(started(&adapter).pop().unwrap().cut.is_none());
    server.stop();
}

#[tokio::test]
async fn undo_is_over_once_a_turn_has_started() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let expected = shown(&client, chat).await;
    let id = CommandId::new_v7();

    rewind(&client, chat, id, &block_id(commands[1]), expected, None).await;

    let next = send_new(&client, chat, "sent").await;

    wait_status(&client, chat, next, CommandStatus::Completed).await;

    let undone = undo(&client, chat, &id.to_string()).await;

    assert_eq!(undone.status, 409);
    assert_eq!(undone.value()["error"], "rewind_stale");
    server.stop();
}
