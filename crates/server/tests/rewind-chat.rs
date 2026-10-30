#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;
use serde_json::Value;

use support::bookmark::{block_id, chat_with_turns, turns};
use support::flow::{create_conversation, send_new, wait_status};
use support::rewind::{rewind, rewind_state, shown, user_rows};
use support::server::TestServer;

#[tokio::test]
async fn rewinding_folds_that_turn_and_every_later_one() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let expected = shown(&client, chat).await;
    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(commands[1]),
        expected,
        None,
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["text"], "prompt 1");
    assert_eq!(reply.value()["state"]["turns"], 2);
    assert_eq!(
        user_rows(&client, chat).await,
        [
            ("prompt 0".to_owned(), false),
            ("prompt 1".to_owned(), true),
            ("prompt 2".to_owned(), true),
        ]
    );
    server.stop();
}

#[tokio::test]
async fn the_minimap_counts_only_turns_a_rewind_left_shown() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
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

    assert_eq!(turns(&client, chat, 10).await.turns, 1);
    server.stop();
}

#[tokio::test]
async fn a_stale_view_is_refused_and_nothing_changes() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let expected = shown(&client, chat).await;
    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(commands[0]),
        expected - 1,
        None,
    )
    .await;

    assert_eq!(reply.status, 409);
    assert_eq!(reply.value()["error"], "rewind_stale");
    assert_eq!(rewind_state(&client, chat).await["rewind"], Value::Null);
    assert!(user_rows(&client, chat).await.iter().all(|row| !row.1));
    server.stop();
}

#[tokio::test]
async fn a_resent_rewind_returns_the_first_result_without_folding_again() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let expected = shown(&client, chat).await;
    let id = CommandId::new_v7();
    let first = rewind(&client, chat, id, &block_id(commands[1]), expected, None).await;
    let again = rewind(&client, chat, id, &block_id(commands[1]), expected, None).await;

    assert_eq!(first.value()["replayed"], false);
    assert_eq!(again.status, 200);
    assert_eq!(again.value()["replayed"], true);
    assert_eq!(first.value()["state"], again.value()["state"]);
    server.stop();
}

#[tokio::test]
async fn a_rewind_is_refused_while_a_run_is_active() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 1).await;
    let expected = shown(&client, chat).await;
    let running = send_new(&client, chat, "[fake:hang]").await;

    wait_status(&client, chat, running, CommandStatus::Running).await;

    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(commands[0]),
        expected,
        None,
    )
    .await;

    assert_eq!(reply.status, 409);
    assert_eq!(reply.value()["error"], "run_active");
    server.stop();
}

#[tokio::test]
async fn a_fresh_chat_has_nothing_to_rewind_to() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let reply = rewind(&client, chat, CommandId::new_v7(), "cmd:nothing", 0, None).await;

    assert_eq!(reply.status, 404);
    server.stop();
}
