#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};

use support::bookmark::{block_id, chat_with_turns};
use support::flow::{send_new, wait_status};
use support::rewind::{fork, rewind, shown};
use support::server::TestServer;

#[tokio::test]
async fn a_fork_of_a_failed_fresh_restart_cannot_resurrect_the_old_session() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 1).await;
    let old = adapter.starts()[0].native_session_id.clone();
    let expected = shown(&client, chat).await;

    assert_eq!(
        rewind(
            &client,
            chat,
            CommandId::new_v7(),
            &block_id(commands[0]),
            expected,
            None
        )
        .await
        .status,
        200
    );
    adapter.push_script(Script::new().end(TurnEndStatus::Failed, Some("before session start")));

    let failed = send_new(&client, chat, "replacement").await;

    wait_status(&client, chat, failed, CommandStatus::Failed).await;

    let copy = ConversationId::new_v7();

    assert_eq!(
        fork(&client, chat, copy, &block_id(failed)).await.status,
        201
    );

    let next = send_new(&client, copy, "fresh fork").await;

    wait_status(&client, copy, next, CommandStatus::Completed).await;

    let started = adapter.starts().pop().unwrap();

    assert!(!started.resume, "a pending fresh cut has no native history");
    assert!(started.cut.is_none());
    assert_ne!(started.native_session_id, old);
    assert_ne!(
        started.native_session_id,
        adapter.starts()[1].native_session_id
    );
    server.stop();
}

#[tokio::test]
async fn an_unresolved_dispatch_cannot_be_included_in_a_fork() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, _) = chat_with_turns(&client, 1).await;

    adapter.push_script(Script::new().session().end(TurnEndStatus::Unknown, None));

    let unknown = send_new(&client, chat, "unknown outcome").await;

    wait_status(&client, chat, unknown, CommandStatus::DispatchUnknown).await;

    let copy = ConversationId::new_v7();
    let reply = fork(&client, chat, copy, &block_id(unknown)).await;

    assert_eq!(reply.status, 422, "{}", reply.body);
    assert_eq!(
        client
            .get(&format!("/v1/conversations/{copy}/blocks"))
            .await
            .status,
        404
    );
    server.stop();
}
