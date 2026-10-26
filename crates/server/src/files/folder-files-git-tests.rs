use super::*;

#[tokio::test]
async fn byte_budgets_stop_reading_before_allocating_an_overlong_entry() {
    let bytes = vec![b'x'; MAX_BYTES + 1];
    let (output, truncated) = bounded_output(bytes.as_slice()).await.unwrap();

    assert!(output.is_empty());
    assert!(truncated);
}

#[tokio::test]
async fn entry_budgets_count_duplicates_and_ignored_paths_before_collection() {
    let bytes = b".zenro-worktrees/ignored\0".repeat(MAX_ENTRIES + 1);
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
