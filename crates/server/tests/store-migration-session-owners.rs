#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::import::{SESSION, fake_session, import, project_at};
use support::recovery::database;
use support::server::TestServer;
use support::workspace::home;

fn owners(conn: &Connection) -> Vec<(String, String)> {
    let mut statement = conn
        .prepare("SELECT native_session_id, conversation_id FROM native_session_owners")
        .unwrap();

    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[tokio::test]
async fn an_older_database_gets_its_imports_claimed_and_keeps_its_data() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;
    let chat = ConversationId::new_v7();

    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 2));
    assert_eq!(
        import(&client, project, "fake", SESSION, chat).await.status,
        201
    );
    server.stop();

    support::schema_undo_session_owners::undo_session_owners(&database(dir.path()));
    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(owners(&conn), vec![(SESSION.to_owned(), chat.to_string())]);
}

#[tokio::test]
async fn an_older_database_gets_kept_agent_sessions_claimed() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let chat = support::flow::create_conversation(&server.client()).await;

    server.stop();

    let conn = database(dir.path());

    conn.execute(
        "INSERT INTO chat_sessions (conversation_id, harness, acp_agent, native_session_id)
         VALUES (?1, 'codex', '', 'kept')",
        [chat.to_string()],
    )
    .unwrap();
    drop(conn);

    support::schema_undo_session_owners::undo_session_owners(&database(dir.path()));
    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    assert_eq!(
        owners(&database(dir.path())),
        vec![("kept".to_owned(), chat.to_string())]
    );
}

#[tokio::test]
async fn a_migrated_database_has_the_same_owner_columns_as_a_new_one() {
    let fresh = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();

    TestServer::start(fresh.path(), FakeAdapter::new(Barriers::new())).stop();
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();
    support::schema_undo_session_owners::undo_session_owners(&database(old.path()));
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();

    let sql = "SELECT group_concat(name) FROM pragma_table_info('native_session_owners')";
    let columns = |dir: &std::path::Path| -> String {
        database(dir).query_row(sql, [], |row| row.get(0)).unwrap()
    };

    assert_eq!(columns(old.path()), columns(fresh.path()));
    assert!(columns(fresh.path()).contains("native_session_id"));
}
