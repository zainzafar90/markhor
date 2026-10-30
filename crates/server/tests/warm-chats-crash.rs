#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, CHILD_DIRECTIVE, FakeAdapter};
use markhor_contract::adapter::Adapter;
use markhor_contract::command::CommandStatus;
use markhor_contract::warm::WarmChatsReply;

use support::flow::{WAIT, create_conversation, send_new, wait_status};
use support::recovery::{alive, database};
use support::server::TestServer;

#[tokio::test]
async fn a_crash_with_a_parked_agent_kills_it_at_the_next_boot() {
    let dir = tempfile::tempdir().unwrap();
    /* outlives the crash, like an orphaned agent */
    let first = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), first.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    let command = send_new(&client, chat, &format!("{CHILD_DIRECTIVE} park me")).await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    let group: u32 = database(dir.path())
        .query_row("SELECT process_group FROM warm_processes", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert!(alive(group), "parked agent outlives its turn");
    server.crash();
    assert_eq!(first.warm_chats(), vec![chat], "the crash left it running");

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let deadline = Instant::now() + WAIT;

    while !first.warm_chats().is_empty() {
        assert!(
            Instant::now() < deadline,
            "boot left the parked agent alive"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let rows: i64 = database(dir.path())
        .query_row("SELECT COUNT(*) FROM warm_processes", [], |row| row.get(0))
        .unwrap();

    assert_eq!(rows, 0);
    let reply: WarmChatsReply = server.client().get("/v1/settings/warm-chats").await.json();

    assert!(reply.warm.is_empty());
}
