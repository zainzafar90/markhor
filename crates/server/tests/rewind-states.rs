#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::adapter::{CutError, TurnEndStatus};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;
use serde_json::json;

use support::bookmark::{block_id, chat_with_turns};
use support::flow::{send_new, wait_status};
use support::rewind::{preview, rewind, shown, user_rows};
use support::server::TestServer;

#[tokio::test]
async fn queued_messages_stay_shown_and_run_after_the_cut_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 1).await;

    adapter.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("boom")),
    );

    let failing = send_new(&client, chat, "this one fails").await;

    wait_status(&client, chat, failing, CommandStatus::Failed).await;

    let queued = send_new(&client, chat, "waiting in the queue").await;
    let expected = shown(&client, chat).await;
    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(failing),
        expected,
        None,
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        user_rows(&client, chat).await,
        [
            ("prompt 0".to_owned(), false),
            ("this one fails".to_owned(), true),
            ("waiting in the queue".to_owned(), false),
        ]
    );

    let resume = client
        .post(
            &format!("/v1/conversations/{chat}/queue/resume"),
            &json!({}),
        )
        .await;

    assert_eq!(resume.status, 200, "{}", resume.body);
    wait_status(&client, chat, queued, CommandStatus::Completed).await;

    let ran = adapter.starts().pop().unwrap();

    assert_eq!(ran.text, "waiting in the queue");
    assert!(ran.cut.is_some(), "the queued message runs after the cut");
    assert_eq!(commands.len(), 1);
    server.stop();
}

#[tokio::test]
async fn a_parked_agent_is_released_before_the_cut_is_stored() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let expected = shown(&client, chat).await;

    assert_eq!(
        markhor_contract::adapter::Adapter::warm_chats(&*adapter),
        vec![chat]
    );

    rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(commands[1]),
        expected,
        None,
    )
    .await;

    assert!(markhor_contract::adapter::Adapter::warm_chats(&*adapter).is_empty());
    server.stop();
}

#[tokio::test]
async fn an_agent_that_refuses_the_cut_leaves_the_chat_alone_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let expected = shown(&client, chat).await;

    adapter.refuse_cuts(Some(CutError::NotFound(
        "that turn is past a compaction".into(),
    )));

    let seen = preview(&client, chat, &block_id(commands[1])).await;

    assert_eq!(seen.value()["chat"]["state"], "unavailable");
    assert_eq!(
        seen.value()["chat"]["reason"],
        "that turn is past a compaction"
    );

    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(commands[1]),
        expected,
        None,
    )
    .await;

    assert_eq!(reply.status, 422);
    assert_eq!(reply.value()["error"], "unsupported");
    assert!(user_rows(&client, chat).await.iter().all(|row| !row.1));
    server.stop();
}

#[tokio::test]
async fn the_first_turn_never_needs_the_agent_to_cut() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;

    adapter.refuse_cuts(Some(CutError::Unsupported));

    let seen = preview(&client, chat, &block_id(commands[0])).await;

    assert_eq!(seen.value()["chat"]["state"], "available");
    assert_eq!(seen.value()["turns"], 2);
    assert_eq!(seen.value()["files"]["state"], "unavailable");
    server.stop();
}
