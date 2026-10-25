#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::checkpoint::{restore, rig, turn, undo, write};
use uuid::Uuid;

#[tokio::test]
async fn undo_keeps_selected_bytes_even_above_the_untracked_capture_limit() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    write(&rig.repo, "asset.bin", "before\n");

    let run = turn(&rig, |repo| {
        std::fs::remove_file(repo.join("asset.bin")).unwrap()
    })
    .await;
    let user_bytes = vec![b'x'; 20 * 1024 * 1024];

    std::fs::write(rig.repo.join("asset.bin"), &user_bytes).unwrap();

    let request = Uuid::now_v7();
    let reply = restore(&rig, run, request, &["asset.bin"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        std::fs::read(rig.repo.join("asset.bin")).unwrap(),
        b"before\n"
    );

    let reply = undo(&rig, request).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        std::fs::read(rig.repo.join("asset.bin")).unwrap(),
        user_bytes
    );
}
