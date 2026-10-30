#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use support::checkpoint::{restore, rig, turn, write};
use support::recovery::database;
use support::schema_undo_checkpoint_safety::undo_v30;
use support::server::TestServer;
use uuid::Uuid;

#[tokio::test]
async fn upgrading_v29_keeps_restores_and_adds_unknown_legacy_safety_modes() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "README.md", "after\n")).await;
    let reply = restore(&rig, run, Uuid::now_v7(), &["README.md"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    rig.server.stop();
    undo_v30(&database(dir.path()));

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let conn = database(dir.path());
    let (version, state, modes): (i64, String, String) = conn
        .query_row(
            "SELECT schema_version, state, safety_modes FROM environment, checkpoint_restores",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(state, "done");
    assert_eq!(modes, "{}");
    server.stop();
}
