use std::os::unix::fs::{PermissionsExt, symlink};

use super::*;
use crate::files::real_tempdir::real_tempdir;

fn code<T: std::fmt::Debug>(result: Result<T, OpError>) -> ErrorCode {
    result.unwrap_err().code()
}

#[test]
fn create_makes_an_empty_file_that_the_owner_can_write() {
    let dir = real_tempdir();
    let made = create_file(dir.path(), "notes.md").unwrap();
    let mode = std::fs::metadata(dir.path().join("notes.md"))
        .unwrap()
        .permissions()
        .mode();

    assert_eq!((made.size, made.hash), (0, hash_hex(&[])));
    assert_eq!(std::fs::read(dir.path().join("notes.md")).unwrap(), b"");
    assert_ne!(mode & 0o200, 0);
}

#[test]
fn create_never_replaces_a_file_or_follows_a_planted_link() {
    let outside = real_tempdir();
    let dir = real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "keep").unwrap();
    std::fs::write(outside.path().join("secret"), "keep").unwrap();
    symlink(outside.path().join("secret"), dir.path().join("link")).unwrap();

    assert_eq!(
        code(create_file(dir.path(), "a.txt")),
        ErrorCode::PathExists
    );
    assert_eq!(code(create_file(dir.path(), "link")), ErrorCode::PathExists);
    assert_eq!(std::fs::read(dir.path().join("a.txt")).unwrap(), b"keep");
    assert_eq!(
        std::fs::read(outside.path().join("secret")).unwrap(),
        b"keep"
    );
}

#[test]
fn create_stays_in_existing_plain_folders_inside_the_root() {
    let outside = real_tempdir();
    let dir = real_tempdir();

    std::fs::create_dir(dir.path().join(".git")).unwrap();
    symlink(outside.path(), dir.path().join("away")).unwrap();

    assert_eq!(
        code(create_file(dir.path(), "nope/a.txt")),
        ErrorCode::PathNotFound
    );
    assert_eq!(
        code(create_file(dir.path(), "away/a.txt")),
        ErrorCode::PathOutsideHome
    );
    assert_eq!(
        code(create_file(dir.path(), ".git/hook")),
        ErrorCode::Unsupported
    );
    assert_eq!(
        code(create_file(dir.path(), "../a.txt")),
        ErrorCode::Invalid
    );
    assert_eq!(
        code(create_file(dir.path(), ".markhor-save-x")),
        ErrorCode::Invalid
    );
    assert!(std::fs::read_dir(outside.path()).unwrap().next().is_none());
}

#[test]
fn rename_moves_a_file_within_and_across_folders() {
    let dir = real_tempdir();

    std::fs::create_dir(dir.path().join("src")).unwrap();
    std::fs::write(dir.path().join("a.txt"), "body").unwrap();

    rename_file(dir.path(), "a.txt", "b.txt").unwrap();
    rename_file(dir.path(), "b.txt", "src/c.txt").unwrap();

    assert!(!dir.path().join("a.txt").exists() && !dir.path().join("b.txt").exists());
    assert_eq!(
        std::fs::read(dir.path().join("src/c.txt")).unwrap(),
        b"body"
    );
}

#[test]
fn rename_never_replaces_a_file() {
    let dir = real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "one").unwrap();
    std::fs::write(dir.path().join("b.txt"), "two").unwrap();

    assert_eq!(
        code(rename_file(dir.path(), "a.txt", "b.txt")),
        ErrorCode::PathExists
    );
    assert_eq!(
        code(rename_file(dir.path(), "a.txt", "a.txt")),
        ErrorCode::PathExists
    );
    assert_eq!(std::fs::read(dir.path().join("a.txt")).unwrap(), b"one");
    assert_eq!(std::fs::read(dir.path().join("b.txt")).unwrap(), b"two");
}

#[test]
fn rename_refuses_links_folders_gaps_and_paths_that_leave_the_root() {
    let outside = real_tempdir();
    let dir = real_tempdir();

    std::fs::create_dir(dir.path().join("sub")).unwrap();
    std::fs::write(dir.path().join("a.txt"), "one").unwrap();
    std::fs::write(outside.path().join("secret"), "keep").unwrap();
    symlink(outside.path().join("secret"), dir.path().join("link")).unwrap();
    symlink(outside.path(), dir.path().join("away")).unwrap();

    assert_eq!(
        code(rename_file(dir.path(), "link", "x")),
        ErrorCode::Unsupported
    );
    assert_eq!(
        code(rename_file(dir.path(), "sub", "x")),
        ErrorCode::Invalid
    );
    assert_eq!(
        code(rename_file(dir.path(), "gone", "x")),
        ErrorCode::PathNotFound
    );
    assert_eq!(
        code(rename_file(dir.path(), "a.txt", "away/a.txt")),
        ErrorCode::PathOutsideHome
    );
    assert_eq!(
        code(rename_file(dir.path(), "away/secret", "x")),
        ErrorCode::PathOutsideHome
    );
    assert_eq!(
        code(rename_file(dir.path(), "a.txt", ".git/a")),
        ErrorCode::Unsupported
    );
    assert_eq!(
        code(rename_file(dir.path(), "a.txt", "../a")),
        ErrorCode::Invalid
    );
    assert_eq!(std::fs::read(dir.path().join("a.txt")).unwrap(), b"one");
    assert_eq!(
        std::fs::read(outside.path().join("secret")).unwrap(),
        b"keep"
    );
}
