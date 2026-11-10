#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;

use support::recovery::database;
use support::server::TestServer;

fn key_table(conn: &Connection) -> Vec<(String, String, bool, i64)> {
    let mut statement = conn
        .prepare(
            "SELECT name, type, \"notnull\", pk FROM pragma_table_info('device_proof_keys')
             ORDER BY cid",
        )
        .unwrap();

    statement
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn version(conn: &Connection) -> i64 {
    conn.query_row("SELECT schema_version FROM environment", [], |row| {
        row.get(0)
    })
    .unwrap()
}

#[tokio::test]
async fn a_v66_database_gains_the_same_empty_key_table_as_a_new_one() {
    let fresh = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();

    TestServer::start(fresh.path(), FakeAdapter::new(Barriers::new())).stop();
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();
    support::schema_undo_steps::undo_to(&database(old.path()), 66);

    assert!(key_table(&database(old.path())).is_empty());

    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();

    let migrated = database(old.path());

    assert_eq!(version(&migrated), SCHEMA_VERSION);
    assert_eq!(key_table(&migrated), key_table(&database(fresh.path())));
    assert_eq!(
        key_table(&migrated)
            .iter()
            .map(|(name, ..)| name.as_str())
            .collect::<Vec<_>>(),
        ["device_id", "public_key", "bound_at_unix"]
    );

    let rows: i64 = migrated
        .query_row("SELECT count(*) FROM device_proof_keys", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(rows, 0);
}

#[tokio::test]
async fn a_key_of_the_wrong_length_is_refused_by_the_table() {
    let dir = tempfile::tempdir().unwrap();

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let refused = database(dir.path()).execute(
        "INSERT INTO device_proof_keys VALUES ('a1a1a1a1a1a1', x'04', 1)",
        [],
    );

    assert!(refused.is_err());
}
