#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use support::checkpoint::{Rig, read, restore, rig, turn, undo, write};
use support::control::reached;
use support::recovery::database;
use support::server::TestServer;
use uuid::Uuid;

#[tokio::test]
async fn undo_is_durable_before_mutation_and_boot_completes_it_after_a_crash() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| {
        write(repo, "README.md", "agent\n");
        write(repo, "new.txt", "agent\n");
    })
    .await;
    let request = Uuid::now_v7();
    let reply = restore(&rig, run, request, &["README.md", "new.txt"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(!rig.repo.join("new.txt").exists());
    rig.barriers.arm(Point::MidRestore);

    let mut pending = Box::pin(undo(&rig, request));
    let state = tokio::select! {
        reply = &mut pending => panic!("undo finished without its crash barrier: {}", reply.body),
        () = reached(&rig.barriers, Point::MidRestore) => {
            database(dir.path()).query_row::<String, _, _>("SELECT state FROM checkpoint_restores", [], |row| row.get(0)).unwrap()
        }
    };

    assert_eq!(state, "undoing");
    assert_eq!(read(&rig.repo, "README.md"), "hello\n");
    assert!(!rig.repo.join("new.txt").exists());
    drop(pending);

    let Rig { server, repo, .. } = rig;

    server.crash();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let state: String = database(dir.path())
        .query_row("SELECT state FROM checkpoint_restores", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(state, "undone");
    assert_eq!(read(&repo, "README.md"), "agent\n");
    assert_eq!(read(&repo, "new.txt"), "agent\n");
    server.stop();
}
