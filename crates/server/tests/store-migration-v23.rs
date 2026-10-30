#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;

use support::recovery::database;
use support::schema_undo_push_owners::undo_v23;
use support::server::TestServer;

#[tokio::test]
async fn legacy_subscriptions_require_new_consent_because_their_device_owner_is_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());

    undo_v23(&conn);
    conn.execute_batch(
        "INSERT INTO push_subscriptions VALUES ('old', 'https://push.test/old', 'key', 'auth', 'now');",
    )
    .unwrap();
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let conn = database(dir.path());
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM push_subscriptions", [], |row| {
            row.get(0)
        })
        .unwrap();
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(count, 0);
    assert_eq!(version, SCHEMA_VERSION);

    server.stop();
}
