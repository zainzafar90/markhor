#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;

use support::flow::create_conversation;
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

const TO_PI: &str = "UPDATE conversations SET harness = 'pi'";

fn pi_checks(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema
         WHERE name IN ('conversations', 'projects') AND sql LIKE '%''pi''%'",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

#[tokio::test]
async fn v9_harness_checks_learn_pi_and_keep_their_rows() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    let server = TestServer::start(dir.path(), adapter.clone());

    create_conversation(&server.client()).await;
    server.stop();

    let old = database(dir.path());

    undo_to(&old, 9);

    assert_eq!(pi_checks(&old), 0);
    assert!(old.execute(TO_PI, []).is_err(), "v9 refuses pi");
    drop(old);

    TestServer::start(dir.path(), adapter).stop();

    let migrated = database(dir.path());
    let version: i64 = migrated
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(pi_checks(&migrated), 2);
    assert_eq!(migrated.execute(TO_PI, []).unwrap(), 1);
    assert!(
        migrated
            .execute("UPDATE conversations SET harness = 'gpt'", [])
            .is_err(),
        "still a check"
    );
}
