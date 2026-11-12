#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use support::recovery::database;
use support::server::TestServer;

const CHAT: &str = "0198a000-0000-7000-8000-0000000000aa";

fn seed_v69(conn: &Connection) {
    conn.execute_batch(&format!(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model, native_session_id,
             last_activity_at, harness)
         VALUES ('{CHAT}', 't', '/w', 'default', 's', 'now', 'fake');
         INSERT INTO blocks (conversation_id, ordinal, block_id, kind, text) VALUES
             ('{CHAT}', 1, 'u1', 'user_text', 'see [a](b)'),
             ('{CHAT}', 2, 'a1', 'assistant_text', 'plain'),
             ('{CHAT}', 3, 'a2', 'assistant_text', 'foo\n```ts\nbar\n```');"
    ))
    .unwrap();
}

fn marks(conn: &Connection) -> Vec<(String, Option<String>)> {
    conn.prepare(
        "SELECT b.block_id, h.marks FROM block_hidden h JOIN blocks b ON b.rowid = h.rowid
         ORDER BY b.ordinal",
    )
    .unwrap()
    .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

#[tokio::test]
async fn a_v69_database_stores_reply_marks_once_and_keeps_them() {
    let dir = tempfile::tempdir().unwrap();
    TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

    let conn = database(dir.path());
    support::schema_undo_steps::undo_to(&conn, 69);
    seed_v69(&conn);
    drop(conn);

    for _ in 0..2 {
        TestServer::start(dir.path(), FakeAdapter::new(Barriers::new())).stop();

        let conn = database(dir.path());
        let (version, cursors): (i64, i64) = conn
            .query_row(
                "SELECT schema_version, (SELECT COUNT(*) FROM block_hidden_fill) FROM environment",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();

        assert_eq!((version, cursors), (SCHEMA_VERSION, 0));
        assert_eq!(
            marks(&conn),
            [
                ("a1".into(), Some(String::new())),
                ("a2".into(), Some("\nfoo\n```ts\nbar\n```".into())),
            ]
        );
    }
}
