use markhor_contract::checkpoint::ChangeKind;

use super::{MAX_SUMMARY_FILES, Named, binary_paths, join_counts, parse_numstat, parse_status};

#[test]
fn every_change_kind_reads_back_with_renames_carrying_the_old_path() {
    let out = b"M\0a.rs\0A\0b.rs\0D\0c.rs\0R100\0old.rs\0new.rs\0T\0t.rs\0";
    let kinds: Vec<(ChangeKind, Option<String>, String)> = parse_status(out);

    assert_eq!(
        kinds,
        vec![
            (ChangeKind::Modified, None, "a.rs".to_owned()),
            (ChangeKind::Added, None, "b.rs".to_owned()),
            (ChangeKind::Deleted, None, "c.rs".to_owned()),
            (
                ChangeKind::Renamed,
                Some("old.rs".to_owned()),
                "new.rs".to_owned()
            ),
            (ChangeKind::Modified, None, "t.rs".to_owned()),
        ]
    );
}

#[test]
fn line_counts_follow_the_new_path_and_binary_files_count_zero() {
    let out = b"3\t1\ta.rs\0-\t-\timg.png\x005\t5\t\0old.rs\0new.rs\0";
    let counts = parse_numstat(out);

    assert_eq!(counts["a.rs"], (3, 1));
    assert_eq!(counts["img.png"], (0, 0));
    assert_eq!(counts["new.rs"], (5, 5));
}

#[test]
fn a_turn_past_the_row_cap_keeps_the_true_total_so_restore_can_refuse() {
    let named: Vec<Named> = (0..MAX_SUMMARY_FILES + 3)
        .map(|at| (ChangeKind::Added, None, format!("f{at}")))
        .collect();
    let summary = join_counts(named, Default::default());

    assert_eq!(summary.changes.len(), MAX_SUMMARY_FILES);
    assert_eq!(summary.total, (MAX_SUMMARY_FILES + 3) as u64);
}

#[test]
fn only_dash_counts_mark_a_file_binary_so_an_empty_edit_is_not_one() {
    let out = b"0\t0\tempty.txt\0-\t-\timg.png\0-\t-\t\0old.bin\0new.bin\0";
    let mut paths: Vec<String> = binary_paths(out).into_iter().collect();

    paths.sort();

    assert_eq!(paths, ["img.png", "new.bin"]);
}
