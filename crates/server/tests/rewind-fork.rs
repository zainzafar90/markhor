#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use markhor_contract::rewind::ForkReply;
use serde_json::Value;

use support::bookmark::{block_id, chat_with_turns};
use support::flow::{journal, of_type, page, send_new, wait_status};
use support::rewind::{fork, user_rows};
use support::server::TestServer;

#[tokio::test]
async fn a_fork_copies_the_history_up_to_that_turn_and_ends_it_with_a_seam() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let copy = ConversationId::new_v7();
    let reply = fork(&client, chat, copy, &block_id(commands[1])).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    let made: ForkReply = reply.json();

    assert_eq!(made.created.conversation_id, copy);
    assert!(made.created.title.ends_with("(fork)"));
    assert!(!made.replayed && !made.truncated);
    assert_eq!(
        user_rows(&client, copy).await,
        [
            ("prompt 0".to_owned(), false),
            ("prompt 1".to_owned(), false)
        ]
    );

    let mut blocks = page(&client, copy).await.blocks;

    blocks.sort_by_key(|block| block.ordinal);

    assert!(matches!(
        &blocks.last().unwrap().kind,
        BlockKind::ForkSeam { source_conversation_id, .. } if *source_conversation_id == chat
    ));
    assert!(
        blocks
            .iter()
            .all(|block| block.command_id.is_none() && block.run_id.is_none()),
        "copied blocks link to nothing in the source"
    );
    server.stop();
}

#[tokio::test]
async fn a_fork_never_touches_the_source_chat() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;

    fork(
        &client,
        chat,
        ConversationId::new_v7(),
        &block_id(commands[0]),
    )
    .await;

    assert_eq!(user_rows(&client, chat).await.len(), 3);
    assert!(user_rows(&client, chat).await.iter().all(|row| !row.1));
    server.stop();
}

#[tokio::test]
async fn a_fork_is_refused_while_the_source_runs() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 1).await;
    let running = send_new(&client, chat, "[fake:hang]").await;

    wait_status(&client, chat, running, CommandStatus::Running).await;

    let reply = fork(
        &client,
        chat,
        ConversationId::new_v7(),
        &block_id(commands[0]),
    )
    .await;

    assert_eq!(reply.status, 409);
    assert_eq!(reply.value()["error"], "run_active");
    server.stop();
}

#[tokio::test]
async fn a_resent_fork_returns_the_first_chat_and_another_source_conflicts() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 1).await;
    let (other, other_commands) = chat_with_turns(&client, 1).await;
    let copy = ConversationId::new_v7();
    let first = fork(&client, chat, copy, &block_id(commands[0])).await;
    let again = fork(&client, chat, copy, &block_id(commands[0])).await;
    let clash = fork(&client, other, copy, &block_id(other_commands[0])).await;

    assert_eq!(first.status, 201);
    assert_eq!(again.status, 200);
    assert_eq!(again.value()["replayed"], true);
    assert_eq!(again.value()["copied"], first.value()["copied"]);
    assert_eq!(clash.status, 409);
    assert_eq!(
        of_type(&journal(&client).await, "conversation.forked").len(),
        1
    );
    server.stop();
}

#[tokio::test]
async fn the_fork_is_journaled_with_its_cut_for_rebuild() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let copy = ConversationId::new_v7();

    fork(&client, chat, copy, &block_id(commands[0])).await;

    let events = journal(&client).await;
    let forked = of_type(&events, "conversation.forked");

    assert!(matches!(
        &forked[0].event,
        Event::ConversationForked(done) if done.source_conversation_id == chat && done.cut.is_some()
    ));
    assert_eq!(forked[0].conversation_id, Some(copy));
    server.stop();
}

#[tokio::test]
async fn a_message_that_is_not_a_turn_cannot_be_forked_from() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, _) = chat_with_turns(&client, 1).await;
    let reply = fork(&client, chat, ConversationId::new_v7(), "cmd:not-a-command").await;

    assert_eq!(reply.status, 404);
    assert_eq!(reply.value().get("error"), Some(&Value::from("not_found")));
    server.stop();
}
