#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::bookmark::{chat_with_turns, turns};
use support::recovery::database;
use support::server::TestServer;

const TURNS_PLAN: &str = "EXPLAIN QUERY PLAN SELECT ordinal, block_id FROM blocks
    WHERE conversation_id = 'x' AND kind = 'user_text' AND rewind_id IS NULL ORDER BY ordinal";

fn turns_plan(conn: &Connection) -> String {
    conn.query_row(TURNS_PLAN, [], |row| row.get(3)).unwrap()
}

#[tokio::test]
async fn a_new_database_reads_turns_from_the_index_alone() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let plan = turns_plan(&database(dir.path()));

    assert!(plan.contains("COVERING INDEX blocks_user_turns"), "{plan}");
}

#[tokio::test]
async fn upgrading_v43_widens_the_turn_index_and_keeps_the_turns() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (chat, _) = chat_with_turns(&server.client(), 3).await;

    server.stop();

    let conn = database(dir.path());

    support::schema_undo_turns_covering::undo_v44(&conn);
    assert!(!turns_plan(&conn).contains("COVERING"));
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let reply = turns(&server.client(), chat, 10).await;

    server.stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(reply.turns, 3);
    assert!(turns_plan(&conn).contains("COVERING INDEX blocks_user_turns"));
}
