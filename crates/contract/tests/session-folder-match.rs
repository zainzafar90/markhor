#![allow(clippy::unwrap_used)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use markhor_contract::session_store::{FolderMatch, same_folder};

fn real_folder() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let real = fs::canonicalize(dir.path()).unwrap().join("Project");

    fs::create_dir(&real).unwrap();

    (dir, real)
}

#[test]
fn a_symlink_to_the_project_matches_in_both_directions() {
    let (_dir, real) = real_folder();
    let link = real.with_file_name("link");

    symlink(&real, &link).unwrap();

    assert!(same_folder(
        link.to_str().unwrap(),
        std::slice::from_ref(&real)
    ));
    assert!(same_folder(
        real.to_str().unwrap(),
        std::slice::from_ref(&link)
    ));
}

#[test]
fn a_recorded_path_in_another_case_matches_on_a_case_insensitive_disk() {
    let (_dir, real) = real_folder();
    let swapped = real.with_file_name("project");

    if !swapped.exists() {
        return;
    }

    assert!(same_folder(
        swapped.to_str().unwrap(),
        std::slice::from_ref(&real)
    ));
}

#[test]
fn another_folder_never_matches() {
    let (_dir, real) = real_folder();
    let other = real.with_file_name("Other");

    fs::create_dir(&other).unwrap();

    assert!(!same_folder(
        other.to_str().unwrap(),
        std::slice::from_ref(&real)
    ));
}

#[test]
fn a_missing_folder_matches_only_its_own_spelling() {
    let (_dir, real) = real_folder();
    let gone = real.with_file_name("gone");

    assert!(FolderMatch::default().ours(gone.to_str().unwrap(), std::slice::from_ref(&gone)));
    assert!(!FolderMatch::default().ours(gone.to_str().unwrap(), std::slice::from_ref(&real)));
}
