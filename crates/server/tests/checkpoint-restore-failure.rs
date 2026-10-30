#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Point;
use support::checkpoint::{read, restore, rig, turn, write};
use support::control::reached;
use support::recovery::database;
use uuid::Uuid;

#[tokio::test]
async fn failed_rollback_stays_retryable_and_never_claims_recovery() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| {
        write(repo, "README.md", "agent\n");
        write(repo, "new.txt", "agent\n");
    })
    .await;

    rig.barriers.arm(Point::MidRestore);

    let restoring = restore(&rig, run, Uuid::now_v7(), &["README.md", "new.txt"]);
    let failing = async {
        reached(&rig.barriers, Point::MidRestore).await;

        assert!(!rig.repo.join("new.txt").exists());
        std::fs::remove_file(rig.repo.join("README.md")).unwrap();
        std::fs::create_dir(rig.repo.join("README.md")).unwrap();
        rig.barriers.release(Point::MidRestore);
    };
    let (reply, ()) = tokio::join!(restoring, failing);
    let state: String = database(dir.path())
        .query_row("SELECT state FROM checkpoint_restores", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(state, "started");
    assert!(!reply.body.contains("files were put back as they were"));
}

#[tokio::test]
async fn a_failed_completion_commit_rolls_back_files_before_returning() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "README.md", "agent\n")).await;

    database(dir.path())
        .execute_batch(
            "CREATE TRIGGER checkpoint_settle_fault BEFORE UPDATE OF state ON checkpoint_restores
         WHEN NEW.state = 'done' BEGIN SELECT RAISE(FAIL, 'settlement fault'); END;",
        )
        .unwrap();

    let reply = restore(&rig, run, Uuid::now_v7(), &["README.md"]).await;

    assert_ne!(reply.status, 200, "{}", reply.body);
    assert_eq!(read(&rig.repo, "README.md"), "agent\n");
    let state: String = database(dir.path())
        .query_row("SELECT state FROM checkpoint_restores", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(state, "recovered");
}
