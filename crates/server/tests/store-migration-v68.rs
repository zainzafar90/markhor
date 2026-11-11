#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::flow::create_conversation;
use support::recovery::database;
use support::server::TestServer;

fn order_column(conn: &Connection) -> Vec<(String, String, bool)> {
    let mut statement = conn
        .prepare(
            "SELECT name, type, \"notnull\" FROM pragma_table_info('conversations')
             WHERE name = 'sort_order'",
        )
        .unwrap();

    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[tokio::test]
async fn a_v67_database_gains_a_null_order_and_refuses_a_negative_one() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    create_conversation(&server.client()).await;
    server.stop();

    let fresh = database(dir.path());
    let expected = order_column(&fresh);

    support::schema_undo_steps::undo_to(&fresh, 67);
    assert!(order_column(&fresh).is_empty());
    drop(fresh);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let (version, order): (i64, Option<i64>) = conn
        .query_row(
            "SELECT (SELECT schema_version FROM environment), sort_order FROM conversations",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(order, None);
    assert_eq!(order_column(&conn), expected);
    assert!(
        conn.execute("UPDATE conversations SET sort_order = -1", [])
            .is_err()
    );
}
