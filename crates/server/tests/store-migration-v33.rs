#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use support::recovery::database;
use support::server::TestServer;

fn table_count(conn: &rusqlite::Connection) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND name = 'pr_drafts'",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

#[tokio::test]
async fn upgrading_v32_adds_the_pr_drafts_table_and_keeps_the_chat() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    support::bookmark::chat_with_turns(&server.client(), 1).await;
    server.stop();

    let conn = database(dir.path());

    assert_eq!(table_count(&conn), 1);
    support::schema_undo_pr_drafts::undo_v33(&conn);
    assert_eq!(table_count(&conn), 0);
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let conn = database(dir.path());
    let (version, chats): (i64, i64) = conn
        .query_row(
            "SELECT schema_version, (SELECT COUNT(*) FROM conversations) FROM environment",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!((version, chats), (SCHEMA_VERSION, 1));
    assert_eq!(table_count(&conn), 1);
    server.stop();
}

#[tokio::test]
async fn a_reply_draft_without_a_thread_is_refused_by_the_table() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());
    let refused = conn.execute(
        "INSERT INTO pr_drafts (repo, number, kind, thread_id, updated_at, body)
         VALUES ('a/b', 1, 'reply', '', 't', '{}')",
        [],
    );

    assert!(
        refused
            .unwrap_err()
            .to_string()
            .contains("CHECK constraint")
    );
}
