#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;
use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_server::SCHEMA_VERSION;

fn has_operation_column(conn: &Connection) -> bool {
    conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('schedule_runs') WHERE name = 'operation_id'",
        [],
        |row| row.get::<_, i64>(0),
    )
    .unwrap()
        == 1
}

#[tokio::test]
async fn upgrading_v41_adds_the_run_operation_id_and_keeps_the_chat() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (_, _) = support::bookmark::chat_with_turns(&server.client(), 1).await;

    server.stop();

    let conn = database(dir.path());

    assert!(has_operation_column(&conn));
    support::schema_undo_schedule_operation::undo_v42(&conn);
    assert!(!has_operation_column(&conn));
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());
    let (version, chats): (i64, i64) = conn
        .query_row(
            "SELECT (SELECT schema_version FROM environment), (SELECT COUNT(*) FROM conversations)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!((version, chats), (SCHEMA_VERSION, 1));
    assert!(has_operation_column(&conn));
}
