#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::checkpoint::{files, preview, read, reason, restore, rig, turn, write};
use uuid::Uuid;

#[tokio::test]
async fn a_skipped_start_file_never_becomes_a_restore_deletion() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    std::fs::write(rig.repo.join("asset.bin"), vec![b'x'; 9 * 1024 * 1024]).unwrap();

    let run = turn(&rig, |repo| write(repo, "asset.bin", "shrunk\n")).await;
    let dry = preview(&rig, run).await;

    assert_eq!(dry.status, 200, "{}", dry.body);
    assert_eq!(
        files(&dry),
        vec![("asset.bin".into(), "delete".into(), "unavailable".into())]
    );

    assert_eq!(reason(&dry, "asset.bin").as_deref(), Some("not_saved"));

    let reply = restore(&rig, run, Uuid::now_v7(), &["asset.bin"]).await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(read(&rig.repo, "asset.bin"), "shrunk\n");
}
