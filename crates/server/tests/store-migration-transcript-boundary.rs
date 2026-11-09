#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FAKE_BOUNDARY, FakeAdapter, Point};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::control::reached;
use support::flow::{create_conversation, send_new};
use support::recovery::{database, wait_reconciled};
use support::server::TestServer;

fn columns(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare("SELECT name FROM pragma_table_info('run_transcript_boundaries')")
        .unwrap();

    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[tokio::test]
async fn an_older_database_migrates_and_a_new_run_recovers_with_its_boundary() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let chat = create_conversation(&server.client()).await;

    server.stop();

    let conn = database(dir.path());

    support::schema_undo_transcript_boundary::undo_transcript_boundary(&conn);
    assert!(columns(&conn).is_empty());
    drop(conn);

    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));

    barriers.arm(Point::AfterCeilingCheck);
    send_new(&server.client(), chat, "live").await;
    reached(&barriers, Point::AfterCeilingCheck).await;
    server.crash();

    let conn = database(dir.path());
    let boundary: i64 = conn
        .query_row(
            "SELECT boundary FROM run_transcript_boundaries",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(boundary, i64::try_from(FAKE_BOUNDARY).unwrap());
    drop(conn);

    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());

    wait_reconciled(&server.client()).await;

    assert_eq!(
        adapter.reconciles()[0].transcript_boundary,
        Some(FAKE_BOUNDARY)
    );
    server.stop();
}

#[tokio::test]
async fn a_migrated_database_has_the_same_shape_as_a_new_one() {
    let fresh = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();

    TestServer::start(fresh.path(), FakeAdapter::new(Barriers::new())).stop();
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();
    support::schema_undo_transcript_boundary::undo_transcript_boundary(&database(old.path()));
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();

    assert_eq!(
        columns(&database(old.path())),
        columns(&database(fresh.path()))
    );
    assert_eq!(columns(&database(fresh.path())), ["run_id", "boundary"]);
}
