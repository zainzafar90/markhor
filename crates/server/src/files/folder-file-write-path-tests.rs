use crate::files::real_tempdir::real_tempdir;
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::path::Path;

use crate::files::write_path::{Located, locate};
use crate::files::write_remove::{is_scratch_path, remove_file, sweep_save_scratch};
use crate::files::write_safe::{Access, Purpose, Staged};

const KEEP: Access = Access {
    exact: None,
    created: 0o666,
};

const DEAD: &str = ".markhor-save-0192f0c4-7b5e-7000-8000-00000000dead";

fn put(at: &Located, text: &str) -> std::io::Result<()> {
    Staged::file(at, text.as_bytes(), Purpose::Save, KEEP)?.commit()
}

fn names(dir: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();

    found.sort();

    found
}

#[test]
fn a_symlinked_parent_folder_is_refused() {
    let outside = real_tempdir();
    let root = real_tempdir();

    symlink(outside.path(), root.path().join("sub")).unwrap();

    let error = locate(root.path(), "sub/a.txt", true).err().unwrap();

    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert!(names(outside.path()).is_empty());
}

#[test]
fn a_git_part_is_refused_in_any_case() {
    let root = real_tempdir();

    for path in [".git/config", "a/.GIT/x", ".Git", "a/.git"] {
        let error = locate(root.path(), path, true).err().unwrap();

        assert_eq!(error.kind(), ErrorKind::InvalidInput, "{path}");
    }
}

#[test]
fn a_root_inside_dot_git_is_refused_for_writes_and_removals() {
    let repo = real_tempdir();
    let inner = repo.path().join(".git");

    std::fs::create_dir(&inner).unwrap();
    std::fs::write(inner.join("config"), "keep").unwrap();

    let error = locate(&inner, "config", false).err().unwrap();

    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert_eq!(
        remove_file(&inner, "config").unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
    assert_eq!(names(&inner), ["config"]);
}

#[test]
fn absolute_parent_and_empty_paths_are_refused() {
    let root = real_tempdir();

    for path in ["", "/etc/passwd", "../x", "a/../../b"] {
        let error = locate(root.path(), path, true).err().unwrap();

        assert_eq!(error.kind(), ErrorKind::InvalidInput, "{path:?}");
    }
}

#[test]
fn missing_folders_are_made_only_when_asked() {
    let root = real_tempdir();

    assert_eq!(
        locate(root.path(), "a/b/c.txt", false)
            .err()
            .unwrap()
            .kind(),
        ErrorKind::NotFound
    );

    put(&locate(root.path(), "a/b/c.txt", true).unwrap(), "x").unwrap();

    assert_eq!(
        std::fs::read_to_string(root.path().join("a/b/c.txt")).unwrap(),
        "x"
    );
}

#[test]
fn a_chat_folder_replaced_by_a_link_is_refused_for_writes_and_removals() {
    let outside = real_tempdir();
    let parent = real_tempdir();
    let chat = parent.path().join("chat");

    std::fs::create_dir(&chat).unwrap();
    std::fs::write(outside.path().join("f"), "keep").unwrap();
    std::fs::rename(&chat, parent.path().join("moved")).unwrap();
    symlink(outside.path(), &chat).unwrap();

    let error = locate(&chat, "a.txt", true).err().unwrap();

    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert_eq!(
        remove_file(&chat, "f").unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
    assert_eq!(names(outside.path()), ["f"]);
}

#[path = "folder-file-write-remove-tests.rs"]
mod remove_tests;
