#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

fn table_count(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table'
         AND name IN ('chat_groups', 'chat_group_members', 'attachment_links')",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

fn insert_group(conn: &Connection, id: &str) {
    conn.execute(
        "INSERT INTO chat_groups (group_id, fingerprint, title, placement, created_at)
         VALUES (?1, 'f', 't', 'worktree', 'now')",
        [id],
    )
    .unwrap();
}

fn insert_member(
    conn: &Connection,
    position: i64,
    chat: &str,
    state: &str,
    failure: Option<&str>,
) -> rusqlite::Result<usize> {
    conn.execute(
        "INSERT INTO chat_group_members (group_id, position, conversation_id, command_id, label,
             harness, state, failure)
         VALUES ('g1', ?1, ?2, hex(randomblob(8)), 'Claude', 'claude', ?3, ?4)",
        rusqlite::params![position, chat, state, failure],
    )
}

#[tokio::test]
async fn upgrading_v35_adds_the_group_tables_and_keeps_the_chat() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    support::bookmark::chat_with_turns(&server.client(), 1).await;
    server.stop();

    let conn = database(dir.path());

    assert_eq!(table_count(&conn), 3);
    support::schema_undo_steps::undo_to(&conn, 35);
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
    assert_eq!(table_count(&conn), 3);
    server.stop();
}

#[tokio::test]
async fn a_fifth_member_is_refused_by_the_table() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());

    insert_group(&conn, "g1");

    for position in 0..4 {
        insert_member(&conn, position, &format!("c{position}"), "started", None).unwrap();
    }

    assert!(insert_member(&conn, 4, "c4", "started", None).is_err());
}

#[tokio::test]
async fn one_chat_cannot_sit_in_two_groups() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());

    insert_group(&conn, "g1");
    insert_group(&conn, "g2");
    insert_member(&conn, 0, "c0", "started", None).unwrap();

    let refused = conn.execute(
        "INSERT INTO chat_group_members (group_id, position, conversation_id, command_id, label,
             harness, state)
         VALUES ('g2', 0, 'c0', 'other', 'Claude', 'claude', 'started')",
        [],
    );

    assert!(refused.unwrap_err().to_string().contains("UNIQUE"));
}

#[tokio::test]
async fn a_failed_member_needs_a_reason_and_a_started_one_has_none() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());

    insert_group(&conn, "g1");

    assert!(insert_member(&conn, 0, "c0", "failed", None).is_err());
    assert!(insert_member(&conn, 1, "c1", "started", Some("why")).is_err());
    assert!(insert_member(&conn, 2, "c2", "failed", Some("why")).is_ok());
}

#[tokio::test]
async fn a_link_cannot_be_half_claimed() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());

    conn.execute_batch("PRAGMA foreign_keys = OFF").unwrap();

    let half = conn.execute(
        "INSERT INTO attachment_links (attachment_id, conversation_id, command_id, position)
         VALUES ('a', 'c', 'cmd', NULL)",
        [],
    );

    assert!(half.is_err());
    assert!(
        conn.execute(
            "INSERT INTO attachment_links (attachment_id, conversation_id) VALUES ('a', 'c')",
            [],
        )
        .is_ok()
    );
}
