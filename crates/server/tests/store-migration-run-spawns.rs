#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::command::CommandStatus;
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::control::reached;
use support::flow::{command_status, create_conversation, send_new};
use support::recovery::database;
use support::server::TestServer;

fn columns(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare("SELECT name FROM pragma_table_info('run_spawns')")
        .unwrap();

    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[tokio::test]
async fn an_older_databases_live_run_stays_unknown_not_started() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let chat = create_conversation(&client).await;

    barriers.arm(Point::AfterCeilingCheck);

    let live = send_new(&client, chat, "live").await;

    reached(&barriers, Point::AfterCeilingCheck).await;
    server.crash();

    let conn = database(dir.path());

    support::schema_undo_run_spawns::undo_run_spawns(&conn);
    assert!(columns(&conn).is_empty());
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let status = command_status(&server.client(), chat, live).await;

    server.stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(status, CommandStatus::DispatchUnknown);
}

#[tokio::test]
async fn a_migrated_database_has_the_same_shape_as_a_new_one() {
    let fresh = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();

    TestServer::start(fresh.path(), FakeAdapter::new(Barriers::new())).stop();
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();
    support::schema_undo_run_spawns::undo_run_spawns(&database(old.path()));
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();

    assert_eq!(
        columns(&database(old.path())),
        columns(&database(fresh.path()))
    );
    assert_eq!(columns(&database(fresh.path())), ["run_id", "attempted_at"]);
}
