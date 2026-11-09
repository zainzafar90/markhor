#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;

use support::bookmark::{block_id, chat_with_turns};
use support::control::reached;
use support::flow::{command_status, send_new};
use support::rewind::fork;
use support::server::TestServer;

/* boot reconcile runs after start returns */
const SETTLE: Duration = Duration::from_millis(300);

#[tokio::test]
async fn a_fork_without_a_reported_session_never_reconciles_against_its_source() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let copy = ConversationId::new_v7();

    assert_eq!(
        fork(&client, chat, copy, &block_id(commands[0]))
            .await
            .status,
        201
    );
    barriers.arm(Point::AfterCeilingCheck);

    let command = send_new(&client, copy, "[fake:reconcile=not_started] forked prompt").await;

    reached(&barriers, Point::AfterCeilingCheck).await;
    server.crash();

    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());

    tokio::time::sleep(SETTLE).await;
    server.stop();

    assert!(
        adapter.reconciles().is_empty(),
        "the source cannot prove a fork was never sent"
    );

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    assert_eq!(
        command_status(&server.client(), copy, command).await,
        CommandStatus::DispatchUnknown
    );
    server.stop();
}
