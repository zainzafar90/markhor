use super::*;

#[test]
fn a_walk_stays_in_its_pinned_folder_after_a_path_swap() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("root");
    let outside = temp.path().join("outside");

    for (dir, name) in [(&root, "inside"), (&outside, "outside")] {
        std::fs::create_dir(dir).unwrap();
        std::fs::write(dir.join(name), "x").unwrap();
    }

    let pinned = Dir::open_pinned(&std::fs::canonicalize(&root).unwrap()).unwrap();

    std::fs::rename(&root, temp.path().join("moved")).unwrap();
    std::os::unix::fs::symlink(&outside, &root).unwrap();

    let (files, truncated) = walk_pinned(pinned, Arc::new(AtomicBool::new(false)));

    assert_eq!(files, ["inside"]);
    assert!(!truncated);
}

#[test]
fn hidden_and_dependency_folders_are_skipped_and_paths_are_relative() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    for path in [
        "src/main.rs",
        "README.md",
        ".git/HEAD",
        "node_modules/x/i.js",
        ".env",
    ] {
        let file = root.join(path);

        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "x").unwrap();
    }

    let (files, truncated) = walk_files(root);

    assert_eq!(files, ["README.md", "src/main.rs"]);
    assert!(!truncated);
}

#[test]
fn a_symlink_is_listed_by_name_but_never_walked_into() {
    let outside = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    std::fs::write(outside.path().join("secret.txt"), "x").unwrap();
    std::fs::write(root.join("a.txt"), "x").unwrap();
    std::os::unix::fs::symlink(root.join("a.txt"), root.join("link.txt")).unwrap();
    std::os::unix::fs::symlink(outside.path(), root.join("away")).unwrap();

    let (files, _) = walk_files(root);

    assert_eq!(files, ["a.txt", "away", "link.txt"]);
}

#[test]
fn empty_directories_cannot_grow_the_walk_queue_without_bound() {
    let dir = tempfile::tempdir().unwrap();

    for at in 0..=2048 {
        std::fs::create_dir(dir.path().join(format!("d{at}"))).unwrap();
    }

    let (files, truncated) = walk_files(dir.path());

    assert!(files.is_empty());
    assert!(truncated, "directory budget was never enforced");
}

#[test]
fn cancelling_the_request_stops_its_background_walk() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::write(dir.path().join("visible.txt"), "x").unwrap();

    let (files, truncated) = walk_cancellable(dir.path(), Arc::new(AtomicBool::new(true)));

    assert!(files.is_empty());
    assert!(truncated);
}
