use std::os::unix::fs::symlink;

use super::tests::{code, put, save};
use super::*;

#[test]
fn dot_git_in_any_case_is_refused_and_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::create_dir(dir.path().join(".git")).unwrap();

    let hash = put(&dir.path().join(".git"), "config", b"[core]\n");

    for path in [".git/config", ".GIT/config", "./.git/config"] {
        assert_eq!(
            code(save(dir.path(), path, "x", &hash)),
            ErrorCode::Unsupported
        );
    }

    assert_eq!(
        std::fs::read(dir.path().join(".git/config")).unwrap(),
        b"[core]\n"
    );
}

#[test]
fn a_symlinked_folder_a_final_symlink_and_a_hard_link_are_refused() {
    let outside = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let hash = put(outside.path(), "f.txt", b"outside\n");

    symlink(outside.path(), root.join("folder")).unwrap();
    symlink(outside.path().join("f.txt"), root.join("link.txt")).unwrap();
    put(root, "a.txt", b"outside\n");
    std::fs::hard_link(root.join("a.txt"), root.join("b.txt")).unwrap();

    assert_eq!(
        code(save(root, "folder/f.txt", "x", &hash)),
        ErrorCode::PathOutsideHome
    );
    assert_eq!(
        code(save(root, "link.txt", "x", &hash)),
        ErrorCode::Unsupported
    );
    assert_eq!(
        code(save(root, "b.txt", "x", &hash)),
        ErrorCode::Unsupported
    );
    assert_eq!(
        std::fs::read(outside.path().join("f.txt")).unwrap(),
        b"outside\n"
    );
}

#[test]
fn escapes_oversize_text_bad_hashes_and_missing_files_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let hash = put(dir.path(), "a.txt", b"x");
    let big = "a".repeat(usize::try_from(MAX_READ_BYTES).unwrap() + 1);

    assert_eq!(
        code(save(dir.path(), "../a.txt", "x", &hash)),
        ErrorCode::Invalid
    );
    assert_eq!(
        code(save(dir.path(), "/etc/hosts", "x", &hash)),
        ErrorCode::Invalid
    );
    assert_eq!(
        code(save(dir.path(), "a.txt", &big, &hash)),
        ErrorCode::Invalid
    );
    assert_eq!(
        code(save(dir.path(), "a.txt", "x", "ABC")),
        ErrorCode::Invalid
    );
    assert_eq!(
        code(save(dir.path(), "none.txt", "x", &hash)),
        ErrorCode::PathNotFound
    );
}
