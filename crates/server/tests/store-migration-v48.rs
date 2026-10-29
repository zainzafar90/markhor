#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::recovery::database;
use support::server::TestServer;
use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_server::SCHEMA_VERSION;

fn has_table(conn: &rusqlite::Connection) -> bool {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND name = 'abandoned_commands'",
        [],
        |row| row.get::<_, i64>(0),
    )
    .unwrap()
        == 1
}

#[tokio::test]
async fn upgrading_v47_adds_the_abandoned_commands_table() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());

    support::schema_undo_abandoned::undo_v48(&conn);
    assert!(!has_table(&conn));
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert!(has_table(&conn));
}
