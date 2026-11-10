#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::auto_resume::set_auto_resume;
use support::flow::create_conversation;
use support::recovery::database;
use support::server::TestServer;

fn auto_resume_column(conn: &Connection) -> Vec<(String, String, Option<String>)> {
    let mut statement = conn
        .prepare(
            "SELECT name, type, dflt_value FROM pragma_table_info('conversations')
             WHERE name = 'auto_resume'",
        )
        .unwrap();

    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[tokio::test]
async fn an_older_database_migrates_with_auto_resume_off_and_can_turn_it_on() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let chat = create_conversation(&server.client()).await;

    server.stop();

    let conn = database(dir.path());

    support::schema_undo_auto_resume::undo_auto_resume(&conn);
    assert!(auto_resume_column(&conn).is_empty());
    drop(conn);

    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    let (version, on): (i64, bool) = conn
        .query_row(
            "SELECT (SELECT schema_version FROM environment), auto_resume FROM conversations",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert!(!on);
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let marked = set_auto_resume(&server.client(), chat, true).await;

    assert_eq!(marked["marks"]["auto_resume"], true);
    server.stop();
}

#[tokio::test]
async fn a_migrated_database_has_the_same_column_as_a_new_one() {
    let fresh = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();

    TestServer::start(fresh.path(), FakeAdapter::new(Barriers::new())).stop();
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();
    support::schema_undo_auto_resume::undo_auto_resume(&database(old.path()));
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();

    assert_eq!(
        auto_resume_column(&database(old.path())),
        auto_resume_column(&database(fresh.path()))
    );
    assert_eq!(
        auto_resume_column(&database(fresh.path())),
        [(
            "auto_resume".to_owned(),
            "INTEGER".to_owned(),
            Some("0".to_owned())
        )]
    );
}
