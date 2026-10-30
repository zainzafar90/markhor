#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_server::SCHEMA_VERSION;

use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::schema_undo_checkpoints::undo_v27;
use support::schema_undo_shared::undo_v26;
use support::server::TestServer;

#[tokio::test]
async fn a_v25_server_gains_steer_runs_and_shared_servers_and_keeps_its_commands() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let first = send_new(&client, chat, "before").await;

    wait_status(&client, chat, first, CommandStatus::Completed).await;
    server.stop();
    undo_v27(&database(dir.path()));
    undo_v26(&database(dir.path()));

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let second = send_new(&client, chat, "after").await;

    wait_status(&client, chat, second, CommandStatus::Completed).await;

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let promoted: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM command_states WHERE steer_run_id IS NOT NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let shared: i64 = conn
        .query_row("SELECT COUNT(*) FROM shared_processes", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!((version, promoted, shared), (SCHEMA_VERSION, 0, 0));

    server.stop();
}
