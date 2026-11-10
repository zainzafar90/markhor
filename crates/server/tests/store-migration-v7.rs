#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_server::SCHEMA_VERSION;

use support::flow::{create_conversation, page, send_new, wait_status};
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

const LINK_PROJECT: &str = "
PRAGMA foreign_keys = ON;
INSERT INTO projects (project_id, name, path, default_harness, created_at, last_active_at)
VALUES ('p1', 'site', '/home/zain/projects/site', 'fake', 'now', 'now');
UPDATE conversations SET project_id = 'p1', archived_at = 'now';
";

#[tokio::test]
async fn a_v7_database_gains_workspaces_and_keeps_history() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let old = create_conversation(&client).await;
    let command = send_new(&client, old, "before the migration").await;

    wait_status(&client, old, command, CommandStatus::Completed).await;
    server.stop();

    let journal_not_null = "SELECT \"notnull\" FROM pragma_table_info('journal')
        WHERE name = 'conversation_id'";
    let old_database = database(dir.path());

    undo_to(&old_database, 7);

    let before: bool = old_database
        .query_row(journal_not_null, [], |row| row.get(0))
        .unwrap();

    assert!(before, "the undo must restore v7's NOT NULL journal");
    drop(old_database);

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();

    assert_eq!(page(&client, old).await.blocks.len(), 3);
    server.stop();

    let conn = database(dir.path());
    let (version, not_null): (i64, bool) = conn
        .query_row(
            &format!("SELECT (SELECT schema_version FROM environment), ({journal_not_null})"),
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert!(!not_null, "project events need a nullable journal column");

    conn.execute_batch(LINK_PROJECT).unwrap();

    let linked: (String, Option<String>, String) = conn
        .query_row(
            "SELECT project_id, worktree_id, archived_at FROM conversations",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();

    assert_eq!(linked, ("p1".to_owned(), None, "now".to_owned()));
    assert!(
        conn.execute("UPDATE conversations SET project_id = 'missing'", [])
            .is_err(),
        "conversations.project_id must reference a project"
    );

    let integrity: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();

    assert_eq!(integrity, "ok");
}
