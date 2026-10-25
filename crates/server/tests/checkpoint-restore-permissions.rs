#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs::{Permissions, set_permissions};
use std::os::unix::fs::PermissionsExt;

use support::checkpoint::{restore, rig, turn, undo, write};
use uuid::Uuid;

#[tokio::test]
async fn restoring_content_keeps_the_users_restrictive_access_permissions() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "README.md", "agent\n")).await;

    set_permissions(rig.repo.join("README.md"), Permissions::from_mode(0o600)).unwrap();

    let reply = restore(&rig, run, Uuid::now_v7(), &["README.md"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        std::fs::metadata(rig.repo.join("README.md"))
            .unwrap()
            .permissions()
            .mode()
            & 0o7777,
        0o600
    );
}

#[tokio::test]
async fn undo_recreating_a_deleted_file_restores_its_exact_access_mode() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "private.txt", "agent\n")).await;

    set_permissions(rig.repo.join("private.txt"), Permissions::from_mode(0o640)).unwrap();

    let request = Uuid::now_v7();
    let reply = restore(&rig, run, request, &["private.txt"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(!rig.repo.join("private.txt").exists());

    let reply = undo(&rig, request).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        std::fs::metadata(rig.repo.join("private.txt"))
            .unwrap()
            .permissions()
            .mode()
            & 0o7777,
        0o640
    );
}

fn mode(path: &std::path::Path) -> u32 {
    std::fs::metadata(path).unwrap().permissions().mode() & 0o7777
}

#[tokio::test]
async fn restoring_files_the_turn_deleted_gives_them_the_normal_umask_modes() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    write(&rig.repo, "tool.sh", "#!/bin/sh\n");
    set_permissions(rig.repo.join("tool.sh"), Permissions::from_mode(0o755)).unwrap();
    write(&rig.repo, "docs/guide.md", "guide\n");

    let run = turn(&rig, |repo| {
        std::fs::remove_file(repo.join("tool.sh")).unwrap();
        std::fs::remove_dir_all(repo.join("docs")).unwrap();
    })
    .await;
    let reply = restore(&rig, run, Uuid::now_v7(), &["docs/guide.md", "tool.sh"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let (plain, folder) = (dir.path().join("plain"), dir.path().join("folder"));

    std::fs::write(&plain, "").unwrap();
    std::fs::create_dir(&folder).unwrap();
    assert_eq!(mode(&rig.repo.join("docs/guide.md")), mode(&plain));
    assert_eq!(mode(&rig.repo.join("docs")), mode(&folder));
    assert_eq!(mode(&rig.repo.join("tool.sh")), mode(&folder));
}
