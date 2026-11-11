#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::symlink;

use support::checkpoint::{restore, rig, turn};
use support::workspace::git;
use uuid::Uuid;

/* macOS refuses non-utf-8 names; Linux keeps them */
#[tokio::test]
async fn restoring_a_file_with_a_non_utf_8_name_puts_back_its_exact_name() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let name = OsString::from_vec(b"bad-\xff.txt".to_vec());

    if std::fs::write(rig.repo.join(&name), "before\n").is_err() {
        return;
    }

    git(&rig.repo, &["add", "-A"]);
    git(&rig.repo, &["commit", "-q", "-m", "bad name"]);

    let run = turn(&rig, |repo| {
        std::fs::write(repo.join(&name), "agent\n").unwrap();
    })
    .await;
    let reply = restore(&rig, run, Uuid::now_v7(), &["bad-\u{fffd}.txt"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(std::fs::read(rig.repo.join(&name)).unwrap(), b"before\n");
    assert!(!rig.repo.join("bad-\u{fffd}.txt").exists());
}

/* macOS refuses non-utf-8 names; Linux keeps them */
#[tokio::test]
async fn restoring_a_file_under_a_non_utf_8_folder_puts_back_its_exact_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let folder = rig.repo.join(OsString::from_vec(b"dir-\xff".to_vec()));

    if std::fs::create_dir(&folder).is_err() {
        return;
    }

    std::fs::write(folder.join("a.txt"), "before\n").unwrap();

    let run = turn(&rig, |_| {
        std::fs::write(folder.join("a.txt"), "agent\n").unwrap();
    })
    .await;
    let reply = restore(&rig, run, Uuid::now_v7(), &["dir-\u{fffd}/a.txt"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(std::fs::read(folder.join("a.txt")).unwrap(), b"before\n");
    assert!(!rig.repo.join("dir-\u{fffd}").exists());
}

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
