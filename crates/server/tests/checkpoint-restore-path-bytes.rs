#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::symlink;

use support::checkpoint::{restore, rig, turn};
use uuid::Uuid;

#[tokio::test]
async fn restoring_a_symlink_preserves_every_target_byte() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let target = OsString::from_vec(b"target-\xff".to_vec());

    symlink(&target, rig.repo.join("link")).unwrap();

    let run = turn(&rig, |repo| {
        std::fs::remove_file(repo.join("link")).unwrap();
        symlink("after", repo.join("link")).unwrap();
    })
    .await;
    let reply = restore(&rig, run, Uuid::now_v7(), &["link"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        std::fs::read_link(rig.repo.join("link"))
            .unwrap()
            .into_os_string(),
        target
    );
}
