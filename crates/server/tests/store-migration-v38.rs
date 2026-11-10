#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

fn has_agent_column(conn: &Connection) -> bool {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('conversations') WHERE name = 'acp_agent'",
            [],
            |row| row.get(0),
        )
        .unwrap();

    count == 1
}

fn tables_allowing_acp(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table'
         AND name IN ('conversations', 'projects') AND sql LIKE '%''acp''%'",
        [],
        |row| row.get(0),
    )
    .unwrap()
}

fn insert_chat(conn: &Connection, id: &str, harness: &str, agent: Option<&str>) -> bool {
    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model, native_session_id,
             last_activity_at, harness, acp_agent)
         VALUES (?1, 't', '/', 'default', 'n', '2026-10-26T00:00:00Z', ?2, ?3)",
        rusqlite::params![id, harness, agent],
    )
    .is_ok()
}

#[tokio::test]
async fn upgrading_v37_allows_acp_chats_adds_the_agent_column_and_keeps_the_chat() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    support::bookmark::chat_with_turns(&server.client(), 1).await;
    server.stop();

    let conn = database(dir.path());

    assert!(has_agent_column(&conn));
    assert_eq!(tables_allowing_acp(&conn), 2);
    support::schema_undo_steps::undo_to(&conn, 37);
    assert!(!has_agent_column(&conn));
    assert_eq!(tables_allowing_acp(&conn), 0);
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
    assert!(has_agent_column(&conn));
    assert_eq!(tables_allowing_acp(&conn), 2);
    server.stop();
}

#[tokio::test]
async fn an_acp_chat_needs_an_agent_id_and_no_other_chat_may_have_one() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());

    assert!(insert_chat(&conn, "a", "acp", Some("hermes")));
    assert!(
        !insert_chat(&conn, "b", "acp", None),
        "acp without an agent"
    );
    assert!(
        !insert_chat(&conn, "c", "claude", Some("hermes")),
        "agent on a native chat"
    );
    assert!(insert_chat(&conn, "d", "claude", None));
    assert!(!insert_chat(&conn, "e", "acp", Some("")), "empty agent id");
    assert!(
        !insert_chat(&conn, "f", "nonsense", None),
        "unknown harness"
    );
}

#[tokio::test]
async fn a_migrated_database_enforces_the_same_agent_rule_as_a_fresh_one() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();
    support::schema_undo_steps::undo_to(&database(dir.path()), 37);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    server.stop();

    let conn = database(dir.path());

    assert!(insert_chat(&conn, "a", "acp", Some("hermes")));
    assert!(!insert_chat(&conn, "b", "acp", None));
    assert!(!insert_chat(&conn, "c", "pi", Some("hermes")));
}
