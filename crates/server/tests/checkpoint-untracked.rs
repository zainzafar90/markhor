#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::checkpoint::{rig, row_of, summary_of, turn, write};
use support::recovery::database;
use support::workspace::git;

fn skips(dir: &std::path::Path, run: markhor_contract::ids::RunId) -> Vec<(String, String)> {
    let conn = database(dir);
    let mut statement = conn
        .prepare(
            "SELECT path, why FROM checkpoint_skips WHERE run_id = ?1 AND kind = 'end' ORDER BY path",
        )
        .unwrap();

    statement
        .query_map([run.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[tokio::test]
async fn a_generated_folder_over_the_file_budget_is_skipped_whole_and_source_files_still_save() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| {
        for at in 0..10_050 {
            write(repo, &format!("generated/part-{at}.txt"), "x");
        }

        write(repo, "src/lib.rs", "pub fn ok() {}\n");
    })
    .await;
    let saved: Vec<String> = summary_of(dir.path(), run)
        .into_iter()
        .map(|row| row.0)
        .collect();

    assert_eq!(saved, vec!["src/lib.rs".to_owned()]);
    assert_eq!(
        skips(dir.path(), run),
        vec![("generated/".to_owned(), "over_budget".to_owned())]
    );
    assert_eq!(row_of(dir.path(), run, "end").status, "partial");
}

#[tokio::test]
async fn a_new_folder_with_its_own_ignore_file_saves_only_what_it_does_not_ignore() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| {
        write(repo, "pkg/.gitignore", "node_modules/\n");
        write(repo, "pkg/index.js", "console.log(1)\n");

        for at in 0..30 {
            write(repo, &format!("pkg/node_modules/dep/f{at}.js"), "junk");
        }
    })
    .await;
    let saved: Vec<String> = summary_of(dir.path(), run)
        .into_iter()
        .map(|row| row.0)
        .collect();

    assert_eq!(
        saved,
        vec!["pkg/.gitignore".to_owned(), "pkg/index.js".to_owned()]
    );
    assert!(skips(dir.path(), run).is_empty());
}

#[tokio::test]
async fn a_nested_repository_is_skipped_by_name_and_never_followed() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| {
        let inner = repo.join("vendor/inner");

        std::fs::create_dir_all(&inner).unwrap();
        git(&inner, &["init", "-q", "-b", "main"]);
        write(repo, "vendor/inner/code.rs", "fn x() {}\n");
        write(repo, "mine.txt", "mine\n");
    })
    .await;
    let saved: Vec<String> = summary_of(dir.path(), run)
        .into_iter()
        .map(|row| row.0)
        .collect();

    assert_eq!(saved, vec!["mine.txt".to_owned()]);
    assert_eq!(
        skips(dir.path(), run),
        vec![("vendor/inner/".to_owned(), "nested_repo".to_owned())]
    );
}
