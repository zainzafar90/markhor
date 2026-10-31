#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_server::SCHEMA_VERSION;

use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::schema_undo_rewinds::undo_v29;
use support::server::TestServer;

#[tokio::test]
async fn a_v28_server_gains_the_rewind_tables_and_keeps_its_chats() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "before the upgrade").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;
    server.stop();
    undo_v29(&database(dir.path()));

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let conn = database(dir.path());

    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    let tables: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE name IN
             ('rewinds', 'run_native_turns', 'forks', 'blocks_rewound')",
            [],
            |row| row.get(0),
        )
        .unwrap();

    let columns: i64 = conn
        .query_row(
            "SELECT (SELECT COUNT(*) FROM pragma_table_info('blocks') WHERE name = 'rewind_id')
                  + (SELECT COUNT(*) FROM pragma_table_info('conversations') WHERE name = 'cut')",
            [],
            |row| row.get(0),
        )
        .unwrap();

    let hidden: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM blocks WHERE rewind_id IS NOT NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(
        (version, tables, columns, hidden),
        (SCHEMA_VERSION, 4, 2, 0)
    );

    wait_status(&server.client(), chat, command, CommandStatus::Completed).await;
    server.stop();
}
