use super::*;

const LINE: &str = "1 .M N... 100644 100644 100644 aaaa bbbb";

fn join(parts: &[&str]) -> String {
    parts.join("\0") + "\0"
}

#[test]
fn a_tracked_branch_reads_ahead_and_behind_from_the_header() {
    let text = join(&[
        "# branch.oid abc",
        "# branch.head markhor/ab12",
        "# branch.upstream origin/markhor/ab12",
        "# branch.ab +2 -1",
    ]);
    let facts = parse_status(&text);

    assert_eq!(facts.branch.as_deref(), Some("markhor/ab12"));
    assert_eq!(facts.upstream.as_deref(), Some("origin/markhor/ab12"));
    assert_eq!((facts.ahead, facts.behind), (Some(2), Some(1)));
    assert!(!facts.detached && !facts.no_commits);
}

#[test]
fn no_upstream_leaves_ahead_and_behind_unknown() {
    let facts = parse_status(&join(&["# branch.oid abc", "# branch.head main"]));

    assert_eq!(
        (facts.ahead, facts.behind, facts.upstream),
        (None, None, None)
    );
}

#[test]
fn a_detached_head_has_no_branch_name() {
    let facts = parse_status(&join(&["# branch.oid abc", "# branch.head (detached)"]));

    assert!(facts.detached);
    assert_eq!(facts.branch, None);
}

#[test]
fn a_repo_without_commits_says_so() {
    let facts = parse_status(&join(&["# branch.oid (initial)", "# branch.head main"]));

    assert!(facts.no_commits);
    assert_eq!(facts.branch.as_deref(), Some("main"));
}

#[test]
fn paths_keep_their_spaces_and_a_rename_carries_its_old_path() {
    let modified = format!("{LINE} dir/my file.ts");
    let renamed = "2 R. N... 100644 100644 100644 aaaa bbbb R100 new name.rs";
    let text = join(&[
        "# branch.head main",
        &modified,
        renamed,
        "old.rs",
        "? notes.md",
    ]);
    let facts = parse_status(&text);
    let paths: Vec<_> = facts.files.iter().map(|f| f.path.as_str()).collect();

    assert_eq!(paths, ["dir/my file.ts", "new name.rs", "notes.md"]);
    assert_eq!(facts.files[1].old_path.as_deref(), Some("old.rs"));
    assert_eq!(facts.files[1].status, DiffFileStatus::Renamed);
    assert_eq!(facts.files[2].status, DiffFileStatus::Added);
}

#[test]
fn deleted_and_added_entries_map_from_the_xy_pair() {
    let added = "1 A. N... 000000 100644 100644 aaaa bbbb a.rs";
    let deleted = "1 .D N... 100644 100644 000000 aaaa bbbb d.rs";
    let facts = parse_status(&join(&[added, deleted]));

    assert_eq!(facts.files[0].status, DiffFileStatus::Added);
    assert_eq!(facts.files[1].status, DiffFileStatus::Deleted);
}

#[test]
fn a_submodule_entry_is_marked_and_a_plain_file_is_not() {
    let submodule = "1 .M SC.. 160000 160000 160000 aaaa bbbb libs/dep";
    let plain = format!("{LINE} src/a.rs");
    let facts = parse_status(&join(&[submodule, &plain]));

    assert!(facts.files[0].submodule);
    assert!(!facts.files[1].submodule);
}

#[test]
fn files_stop_at_the_cap_but_the_count_goes_on() {
    let lines: Vec<String> = (0..STATUS_FILE_CAP + 5)
        .map(|n| format!("? f{n}"))
        .collect();
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let facts = parse_status(&join(&refs));

    assert_eq!(facts.files.len(), STATUS_FILE_CAP);
    assert_eq!(facts.changed as usize, STATUS_FILE_CAP + 5);
}
