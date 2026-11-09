#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;

use support::bookmark::{block_id, chat_with_turns};
use support::flow::{send_new, wait_status};
use support::recovery::database;
use support::rewind::fork;
use support::server::TestServer;

/* a fork stored before the tail pin existed */
const UNPIN: &str = "UPDATE conversations SET cut = json_set(cut, '$.cut.keep_until', NULL)
    WHERE cut IS NOT NULL";

#[tokio::test]
async fn an_old_fork_with_no_boundary_is_repaired_when_it_first_runs() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let copy = ConversationId::new_v7();
    let second_run = adapter.starts()[1].run_id;

    assert_eq!(
        fork(&client, chat, copy, &block_id(commands[1]))
            .await
            .status,
        201
    );
    server.stop();
    database(dir.path()).execute_batch(UNPIN).unwrap();

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let next = send_new(&client, copy, "in the fork").await;

    wait_status(&client, copy, next, CommandStatus::Completed).await;

    let cut = adapter.starts().pop().unwrap().cut.unwrap();

    assert_eq!(cut.keep_until, Some(format!("fake-tail:{second_run}")));
    server.stop();
}
