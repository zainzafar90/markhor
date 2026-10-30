use super::*;

#[test]
fn a_crashed_saves_scratch_is_swept_from_that_folder_only() {
    let root = real_tempdir();

    std::fs::create_dir(root.path().join("sub")).unwrap();
    std::fs::write(root.path().join("a.txt"), "x").unwrap();
    std::fs::write(root.path().join(DEAD), "half").unwrap();
    std::fs::write(root.path().join(".markhor-restore-other"), "keep").unwrap();
    std::fs::write(root.path().join("sub").join(DEAD), "other folder").unwrap();

    let at = locate(root.path(), "a.txt", false).unwrap();

    assert_eq!(sweep_save_scratch(&at.dir, &at.name).unwrap(), 1);
    assert_eq!(
        names(root.path()),
        [".markhor-restore-other", "a.txt", "sub"]
    );
    assert_eq!(names(&root.path().join("sub")), [DEAD]);
}

#[test]
fn the_sweep_keeps_user_files_that_only_share_the_prefix() {
    let root = real_tempdir();
    let own = ".markhor-save-0192f0c4-7b5e-7000-8000-000000000001";

    std::fs::write(root.path().join(".markhor-save-notes.txt"), "mine").unwrap();
    std::fs::write(root.path().join(own), "the file being saved").unwrap();
    std::fs::write(root.path().join(DEAD), "half").unwrap();

    let at = locate(root.path(), own, false).unwrap();

    assert_eq!(sweep_save_scratch(&at.dir, &at.name).unwrap(), 1);
    assert_eq!(names(root.path()), [own, ".markhor-save-notes.txt"]);
}

#[test]
fn removing_a_file_prunes_only_the_folders_it_empties() {
    let root = real_tempdir();

    std::fs::create_dir_all(root.path().join("a/b/c")).unwrap();
    std::fs::write(root.path().join("a/b/c/f"), "x").unwrap();
    std::fs::write(root.path().join("a/keep"), "x").unwrap();

    remove_file(root.path(), "a/b/c/f").unwrap();

    assert_eq!(names(&root.path().join("a")), ["keep"]);
    assert!(root.path().exists());
}

#[test]
fn removing_a_missing_file_is_not_an_error() {
    let root = real_tempdir();

    std::fs::create_dir(root.path().join("a")).unwrap();

    remove_file(root.path(), "a/gone").unwrap();

    assert!(root.path().join("a").is_dir());
}

#[test]
fn removing_through_a_symlinked_folder_is_refused() {
    let outside = real_tempdir();
    let root = real_tempdir();

    std::fs::write(outside.path().join("f"), "keep").unwrap();
    symlink(outside.path(), root.path().join("sub")).unwrap();

    assert!(remove_file(root.path(), "sub/f").is_err());
    assert_eq!(names(outside.path()), ["f"]);
}

#[test]
fn only_scratch_names_are_hidden_from_the_tree() {
    assert!(is_scratch_path("src/.markhor-save-0192"));
    assert!(is_scratch_path(".markhor-restore-0192"));
    assert!(!is_scratch_path("src/.markhor-save/real.rs"));
    assert!(!is_scratch_path("src/save.rs"));
}

#[test]
fn removing_a_file_whose_folders_were_already_pruned_is_a_finished_removal() {
    let root = real_tempdir();

    remove_file(root.path(), "new/sub/file").unwrap();

    assert!(names(root.path()).is_empty());
}
