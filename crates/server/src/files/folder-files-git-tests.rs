use super::*;

#[tokio::test]
async fn git_listing_uses_the_pinned_folder_after_its_name_is_replaced() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("repo");
    let outside = temp.path().join("outside");

    for (dir, name) in [(&root, "inside"), (&outside, "outside")] {
        std::fs::create_dir(dir).unwrap();
        let done = std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(dir)
            .status()
            .unwrap();

        assert!(done.success());
        std::fs::write(dir.join(name), "x").unwrap();
    }

    let pinned = Dir::open_pinned(&std::fs::canonicalize(&root).unwrap()).unwrap();

    std::fs::rename(&root, temp.path().join("moved")).unwrap();
    std::os::unix::fs::symlink(&outside, &root).unwrap();

    let listing = git_files_at(&pinned).await.unwrap().unwrap();

    assert_eq!(listing.files, ["inside"]);
}

#[tokio::test]
async fn git_listing_needs_no_path_once_the_folder_is_pinned() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("repo");

    std::fs::create_dir(&root).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap()
            .success()
    );
    std::fs::write(root.join("kept"), "x").unwrap();

    let pinned = Dir::open_pinned(&std::fs::canonicalize(&root).unwrap()).unwrap();

    std::fs::rename(&root, temp.path().join("moved")).unwrap();

    let listing = git_files_at(&pinned).await.unwrap().unwrap();

    assert_eq!(listing.files, ["kept"]);
}

#[tokio::test]
async fn byte_budgets_stop_reading_before_allocating_an_overlong_entry() {
    let bytes = vec![b'x'; MAX_BYTES + 1];
    let (output, truncated) = bounded_output(bytes.as_slice()).await.unwrap();

    assert!(output.is_empty());
    assert!(truncated);
}

#[tokio::test]
async fn entry_budgets_count_duplicates_and_ignored_paths_before_collection() {
    let bytes = b".markhor-worktrees/ignored\0".repeat(MAX_ENTRIES + 1);
    let (output, truncated) = bounded_output(bytes.as_slice()).await.unwrap();

    assert_eq!(
        output.iter().filter(|byte| **byte == 0).count(),
        MAX_ENTRIES
    );
    assert!(truncated);
}

#[tokio::test]
async fn reaching_an_enumeration_budget_kills_and_reaps_the_producer() {
    let mut command = tokio::process::Command::new("/bin/sh");

    command
        .args(["-c", "while :; do printf 'same\\000'; done"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true);

    let mut scan = GitScan(command.spawn().unwrap());
    let listing = scan_output(&mut scan).await.unwrap().unwrap();

    assert!(listing.truncated);
    assert_eq!(listing.files, ["same"]);
    assert!(
        scan.0.try_wait().unwrap().is_some(),
        "producer was not reaped"
    );
}

#[tokio::test]
async fn output_that_ends_exactly_on_the_entry_budget_is_not_truncated() {
    let bytes = b"a\0".repeat(MAX_ENTRIES);
    let (output, truncated) = bounded_output(bytes.as_slice()).await.unwrap();

    assert_eq!(output, bytes);
    assert!(!truncated);
}
