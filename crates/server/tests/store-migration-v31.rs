#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use support::checkpoint::{restore, rig, turn, write};
use support::recovery::database;
use support::schema_undo_checkpoint_recovery::undo_v31;
use support::server::TestServer;
use uuid::Uuid;

#[tokio::test]
async fn upgrading_v30_keeps_restore_paths_and_accepts_recoverable_undo() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "README.md", "after\n")).await;
    let reply = restore(&rig, run, Uuid::now_v7(), &["README.md"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    rig.server.stop();
    undo_v31(&database(dir.path()));

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let conn = database(dir.path());
    let (version, state, path): (i64, String, String) = conn
        .query_row(
            "SELECT schema_version, state, path FROM environment, checkpoint_restores r
         JOIN checkpoint_restore_paths p ON p.restore_id = r.restore_id",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(state, "done");
    assert_eq!(path, "README.md");
    conn.execute("UPDATE checkpoint_restores SET state = 'undoing'", [])
        .unwrap();

    let violations: i64 = conn
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(violations, 0);
    server.stop();
}
