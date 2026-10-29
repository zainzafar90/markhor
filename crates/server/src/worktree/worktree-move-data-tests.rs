#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::worktree::move_local::move_to_local;
use crate::worktree::move_test_world::{git, world};

#[tokio::test]
async fn local_move_preserves_non_utf8_bytes() {
    let world = world().await;
    let bytes = b"hello\nnon-utf8: \xff\n";

    std::fs::write(world.folder.join("README.md"), bytes).unwrap();
    git(&world.folder, &["add", "README.md"]);
    move_to_local(&world.ctx, world.chat).await.unwrap();

    assert_eq!(
        std::fs::read(world.project.join("README.md")).unwrap(),
        bytes
    );
    assert!(!world.folder.exists());
}

#[tokio::test]
async fn local_move_refuses_ignored_files_before_any_change() {
    let world = world().await;

    std::fs::write(world.folder.join(".env"), "KEEP=private\n").unwrap();
    std::fs::write(world.folder.join("README.md"), "worktree edits\n").unwrap();

    let result = move_to_local(&world.ctx, world.chat).await;

    assert!(result.is_err(), "ignored file must refuse the move");
    assert!(result.unwrap_err().to_string().contains("ignored files"));
    assert!(world.folder.exists());
    assert_eq!(
        std::fs::read_to_string(world.folder.join(".env")).unwrap(),
        "KEEP=private\n"
    );
    assert_eq!(
        std::fs::read_to_string(world.project.join("README.md")).unwrap(),
        "hello\n"
    );
}

#[test]
fn untracked_transfer_refuses_destination_symlink_escape() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    let target = dir.path().join("target");
    let outside = dir.path().join("outside");

    std::fs::create_dir_all(source.join("config")).unwrap();
    std::fs::create_dir(&target).unwrap();
    std::fs::create_dir(&outside).unwrap();

    let source = std::fs::canonicalize(source).unwrap();
    let target = std::fs::canonicalize(target).unwrap();

    std::fs::write(source.join("config/file"), "preserved\n").unwrap();
    std::os::unix::fs::symlink(&outside, target.join("config")).unwrap();

    let copied = crate::worktree::patch::copy_untracked(&source, &target, &["config/file".into()]);

    assert!(copied.is_err());
    assert!(!outside.join("file").exists());
    assert_eq!(
        std::fs::read_to_string(source.join("config/file")).unwrap(),
        "preserved\n"
    );
}
