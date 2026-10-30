#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;

use support::bookmark::{block_id, chat_with_turns};
use support::flow::{send_new, wait_status};
use support::rewind::fork;
use support::server::TestServer;

#[tokio::test]
async fn the_first_send_in_a_fork_forks_the_source_session_at_the_next_turn() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let copy = ConversationId::new_v7();
    let session = adapter.starts()[2].native_session_id.clone();
    let second_run = adapter.starts()[1].run_id;
    let third_run = adapter.starts()[2].run_id;

    fork(&client, chat, copy, &block_id(commands[1])).await;

    let next = send_new(&client, copy, "in the fork").await;

    wait_status(&client, copy, next, CommandStatus::Completed).await;

    let forked = adapter.starts().pop().unwrap();
    let cut = forked.cut.unwrap();

    assert_eq!(forked.conversation_id, copy);
    assert!(forked.resume);
    assert_eq!(forked.native_session_id, session);
    assert_eq!(cut.drops_run, Some(third_run));
    assert_eq!(cut.keep_until, Some(format!("fake-cut:{third_run}")));
    assert!(cut.single, "only the last turn is dropped");
    assert_ne!(second_run, third_run);
    server.stop();
}

#[tokio::test]
async fn forking_from_the_latest_turn_forks_the_session_at_that_turns_tail() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let copy = ConversationId::new_v7();
    let second_run = adapter.starts()[1].run_id;

    fork(&client, chat, copy, &block_id(commands[1])).await;

    let next = send_new(&client, copy, "in the fork").await;

    wait_status(&client, copy, next, CommandStatus::Completed).await;

    let cut = adapter.starts().pop().unwrap().cut.unwrap();

    assert_eq!(cut.drops_run, None);
    assert_eq!(cut.keep_until, Some(format!("fake-tail:{second_run}")));
    server.stop();
}
