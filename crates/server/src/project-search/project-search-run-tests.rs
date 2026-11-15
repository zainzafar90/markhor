use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use super::*;
use crate::project_search::index_entry::MAX_FILE_BYTES;

fn git(root: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .status()
        .unwrap();

    assert!(done.success(), "git {args:?}");
}

fn request(text: &str) -> SearchRequest {
    SearchRequest {
        text: text.to_owned(),
        case_sensitive: true,
        whole_word: false,
        regex: false,
        within: None,
    }
}

fn folder_with_a_huge_file() -> tempfile::TempDir {
    let dir = crate::files::real_tempdir::real_tempdir();
    let huge = format!("needle\n{}", "x".repeat(MAX_FILE_BYTES as usize + 1));

    std::fs::write(dir.path().join("huge.txt"), huge).unwrap();
    std::fs::write(dir.path().join("small.txt"), "needle\n").unwrap();

    dir
}

fn names(searched: &Searched) -> Vec<&str> {
    searched
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect()
}

#[tokio::test]
async fn git_never_loads_a_file_past_the_index_size_cap_in_a_repo() {
    let dir = folder_with_a_huge_file();

    git(dir.path(), &["init", "-q"]);

    let searched = git_search(dir.path(), &request("needle"), Arc::new(()))
        .await
        .unwrap();

    assert_eq!(names(&searched), ["small.txt"]);
    assert!(!searched.partial);
}

#[tokio::test]
async fn git_never_loads_a_file_past_the_index_size_cap_outside_a_repo() {
    let dir = folder_with_a_huge_file();
    let searched = git_search(dir.path(), &request("needle"), Arc::new(()))
        .await
        .unwrap();

    assert_eq!(names(&searched), ["small.txt"]);
}

#[tokio::test]
async fn a_file_name_with_a_newline_is_one_result_not_two_paths() {
    let dir = crate::files::real_tempdir::real_tempdir();

    git(dir.path(), &["init", "-q"]);
    std::fs::write(dir.path().join("actual\nother.txt"), "needle here\n").unwrap();
    std::fs::write(dir.path().join("other.txt"), "plain\n").unwrap();

    let searched = git_search(dir.path(), &request("needle"), Arc::new(()))
        .await
        .unwrap();

    assert_eq!(names(&searched), ["actual\nother.txt"]);
}

#[tokio::test]
async fn a_regex_is_matched_by_the_bounded_matcher_not_by_git_pcre() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let mut regex = request("^[a-z&&[^c]]+$");

    git(dir.path(), &["init", "-q"]);
    std::fs::write(dir.path().join("yes.txt"), "abd\n").unwrap();
    std::fs::write(dir.path().join("no.txt"), "abc\n").unwrap();

    regex.regex = true;

    let searched = git_search(dir.path(), &regex, Arc::new(())).await.unwrap();

    assert_eq!(names(&searched), ["yes.txt"]);
}
