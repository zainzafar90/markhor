#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Script;
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use serde_json::json;

use support::checkpoint::{digest, rig, row_of, rows, summary_of, turn, turn_ending, write};
use support::flow::{create_conversation, journal, of_type, send_new, wait_status};
use support::recovery::database;
use support::workspace::git;

#[tokio::test]
async fn a_finished_turn_saves_a_start_and_an_end_with_what_it_changed() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| {
        write(repo, "README.md", "hello\nworld\n");
        write(repo, "src/new.rs", "fn main() {}\n");
    })
    .await;
    let start = row_of(dir.path(), run, "start");
    let end = row_of(dir.path(), run, "end");

    assert_eq!(
        (start.status.as_str(), end.status.as_str()),
        ("ready", "ready")
    );
    assert_eq!(
        summary_of(dir.path(), run),
        vec![
            ("README.md".to_owned(), "modified".to_owned(), 1, 0),
            ("src/new.rs".to_owned(), "added".to_owned(), 1, 0),
        ],
        "an untracked file the agent made counts"
    );
}

#[tokio::test]
async fn every_way_a_turn_can_end_still_saves_the_end_checkpoint() {
    let endings = [
        (TurnEndStatus::Failed, CommandStatus::Failed),
        (TurnEndStatus::Interrupted, CommandStatus::Interrupted),
    ];

    for (end, settled) in endings {
        let dir = tempfile::tempdir().unwrap();
        let rig = rig(dir.path()).await;
        let run = turn_ending(&rig, |repo| write(repo, "a.txt", "1"), end, settled).await;

        assert_eq!(
            row_of(dir.path(), run, "end").status,
            "ready",
            "{settled:?}"
        );
        assert_eq!(summary_of(dir.path(), run).len(), 1, "{settled:?}");
    }
}

#[tokio::test]
async fn a_checkpoint_event_reaches_every_device_for_both_ends_of_a_turn() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    turn(&rig, |repo| write(repo, "a.txt", "1")).await;

    let events = journal(&rig.client).await;
    let captured = of_type(&events, "checkpoint.captured");
    let kinds: Vec<_> = captured
        .iter()
        .map(|event| serde_json::to_value(event).unwrap()["data"]["kind"].clone())
        .collect();

    assert_eq!(kinds, vec![json!("start"), json!("end")]);
}

#[tokio::test]
async fn turns_never_write_one_byte_into_the_checkout_git_dir() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let before = digest(&rig.repo.join(".git"));

    for round in 0..8 {
        turn(&rig, |repo| {
            write(repo, &format!("f{round}.txt"), &format!("round {round}"));
        })
        .await;
    }

    assert_eq!(digest(&rig.repo.join(".git")), before);
    assert_eq!(rows(dir.path()).len(), 16);
}

#[tokio::test]
async fn ignored_folders_are_never_saved_and_big_untracked_files_are_skipped_and_listed() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    write(&rig.repo, ".gitignore", "node_modules/\n");
    git(&rig.repo, &["add", ".gitignore"]);
    git(&rig.repo, &["commit", "-q", "-m", "ignore"]);

    let run = turn(&rig, |repo| {
        write(repo, "node_modules/dep/index.js", "junk");
        write(repo, "kept.txt", "kept");
        std::fs::write(repo.join("huge.bin"), vec![7_u8; 9 * 1024 * 1024]).unwrap();
    })
    .await;
    let end = row_of(dir.path(), run, "end");
    let conn = database(dir.path());
    let mut statement = conn
        .prepare("SELECT path, why FROM checkpoint_skips WHERE run_id = ?1 AND kind = 'end'")
        .unwrap();
    let skipped: Vec<(String, String)> = statement
        .query_map([run.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let saved: Vec<String> = summary_of(dir.path(), run)
        .into_iter()
        .map(|row| row.0)
        .collect();

    assert_eq!(end.status, "partial");
    assert_eq!(end.reason.as_deref(), Some("too_big"));
    assert_eq!(skipped, vec![("huge.bin".to_owned(), "too_big".to_owned())]);
    assert_eq!(
        saved,
        vec!["kept.txt".to_owned()],
        "node_modules stayed out"
    );
}

#[tokio::test]
async fn a_folder_that_is_not_a_git_repo_records_why_nothing_was_saved() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    std::fs::remove_dir_all(rig.repo.join(".git")).unwrap();

    let run = turn(&rig, |repo| write(repo, "a.txt", "1")).await;
    let start = row_of(dir.path(), run, "start");

    assert_eq!(
        (start.status.as_str(), start.reason.as_deref()),
        ("missing", Some("not_git"))
    );
}

#[tokio::test]
async fn a_chat_with_no_project_gets_no_checkpoints_and_no_events() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let loose = create_conversation(&rig.client).await;

    rig.adapter
        .push_script(Script::new().session().text("ok").completed());

    let command = send_new(&rig.client, loose, "hi").await;

    wait_status(&rig.client, loose, command, CommandStatus::Completed).await;

    assert!(rows(dir.path()).is_empty());
    assert!(of_type(&journal(&rig.client).await, "checkpoint.captured").is_empty());
}
