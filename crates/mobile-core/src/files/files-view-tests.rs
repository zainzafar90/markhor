use markhor_contract::folder_files::{FileEdit, ReadOnlyReason};
use markhor_contract::ids::EnvironmentId;

use crate::files::files_demo::{demo_file, demo_files};
use crate::files::files_path::{file_path, folder_path, parent_of};
use crate::files::files_view::{FileBody, MAX_FILE_LINES, file_view, folder_view};

fn names(folder: &str) -> Vec<(String, bool)> {
    let listing = demo_files(EnvironmentId::new_v7());

    folder_view(listing, folder)
        .expect("listed")
        .entries
        .into_iter()
        .map(|entry| (entry.name, entry.is_folder))
        .collect()
}

#[test]
fn folders_come_before_files() {
    let root = names("");

    assert_eq!(root[0], ("src".to_owned(), true));
    assert_eq!(root[1], ("Cargo.toml".to_owned(), false));
    assert_eq!(names("src").len(), 2);
}

#[test]
fn a_missing_folder_is_not_found() {
    let listing = demo_files(EnvironmentId::new_v7());
    let failure = folder_view(listing, "nope").expect_err("missing");

    assert_eq!(failure.class(), "rejected");
}

#[test]
fn parents_walk_up_to_the_root() {
    assert_eq!(parent_of("a/b"), Some("a".to_owned()));
    assert_eq!(parent_of("a"), Some(String::new()));
    assert_eq!(parent_of(""), None);
}

#[test]
fn paths_cannot_escape_the_workspace() {
    for bad in ["/etc/passwd", "../x", "a/../b", "a\\b", "a\0b", "./a"] {
        assert!(file_path(bad).is_err(), "{bad}");
        assert!(folder_path(bad).is_err(), "{bad}");
    }

    assert!(file_path("").is_err());
    assert_eq!(file_path("a//b/").expect("clean"), "a/b");
    assert_eq!(folder_path("").expect("root"), "");
}

#[test]
fn text_files_open_as_lines() {
    let file = demo_file(EnvironmentId::new_v7(), "src/main.rs").expect("demo file");

    assert!(matches!(
        file_view(file).body,
        FileBody::Text { cut: false, .. }
    ));
    assert!(demo_file(EnvironmentId::new_v7(), "missing").is_none());
}

#[test]
fn long_files_are_cut_at_the_line_cap() {
    let mut file = demo_file(EnvironmentId::new_v7(), "src/main.rs").expect("demo file");

    file.text = "x\n".repeat(MAX_FILE_LINES + 5);

    match file_view(file).body {
        FileBody::Text { lines, cut } => assert!(cut && lines.len() == MAX_FILE_LINES),
        other => panic!("{other:?}"),
    }
}

#[test]
fn binary_and_large_files_get_a_plain_state() {
    let mut file = demo_file(EnvironmentId::new_v7(), "src/main.rs").expect("demo file");

    file.edit = FileEdit::ReadOnly {
        reason: ReadOnlyReason::Binary,
    };
    assert_eq!(file_view(file.clone()).body, FileBody::Binary);

    file.edit = FileEdit::ReadOnly {
        reason: ReadOnlyReason::TooLarge,
    };
    assert!(matches!(file_view(file).body, FileBody::TooLarge { .. }));
}
