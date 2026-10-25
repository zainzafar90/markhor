#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::Value;
use uuid::Uuid;
use zenro_contract::checkpoint::RestorePreview;
use zenro_contract::ids::RunId;

use support::checkpoint::{Rig, digest, preview, read, restore, rig, turn, undo, write};
use support::workspace::{error_code, git};

fn files(reply: &support::client::HttpReply) -> Vec<(String, String, String)> {
    let preview: RestorePreview = reply.json();

    preview
        .files
        .iter()
        .map(|file| {
            let state = serde_json::to_value(file).unwrap();

            (
                file.path.clone(),
                state["action"].as_str().unwrap().to_owned(),
                state["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/* turn 1 edits README and adds new.txt; turn 2 edits README again */
async fn two_turns(rig: &Rig) -> (RunId, RunId) {
    let first = turn(rig, |repo| {
        write(repo, "README.md", "turn one\n");
        write(repo, "new.txt", "made by the agent\n");
    })
    .await;
    let second = turn(rig, |repo| write(repo, "README.md", "turn two\n")).await;

    (first, second)
}

#[tokio::test]
async fn the_dry_run_lists_only_what_the_rewound_turns_touched_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, second) = two_turns(&rig).await;

    write(&rig.repo, "mine.txt", "the user's own file\n");

    let before = digest(&rig.repo);
    let both = preview(&rig, first).await;
    let last = preview(&rig, second).await;

    assert_eq!(both.status, 200, "{}", both.body);
    assert_eq!(
        files(&both),
        vec![
            ("README.md".into(), "write".into(), "clean".into()),
            ("new.txt".into(), "delete".into(), "clean".into()),
        ]
    );
    assert_eq!(
        files(&last),
        vec![("README.md".into(), "write".into(), "clean".into())]
    );
    assert_eq!(digest(&rig.repo), before, "a dry run writes nothing");
}

#[tokio::test]
async fn restore_changes_only_those_files_and_keeps_the_users_other_work() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;

    write(&rig.repo, "mine.txt", "the user's own file\n");

    let reply = restore(&rig, first, Uuid::now_v7(), &["README.md", "new.txt"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        read(&rig.repo, "README.md"),
        "hello\n",
        "back to before turn 1"
    );
    assert!(
        !rig.repo.join("new.txt").exists(),
        "a file the turn made is removed"
    );
    assert_eq!(read(&rig.repo, "mine.txt"), "the user's own file\n");
}

#[tokio::test]
async fn unticked_files_stay_and_a_file_you_edited_since_is_marked_changed() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;

    write(&rig.repo, "README.md", "edited by hand after the turn\n");

    let dry = preview(&rig, first).await;

    assert_eq!(
        files(&dry)[0],
        ("README.md".into(), "write".into(), "changed_since".into())
    );

    let reply = restore(&rig, first, Uuid::now_v7(), &["new.txt"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        read(&rig.repo, "README.md"),
        "edited by hand after the turn\n"
    );
    assert!(!rig.repo.join("new.txt").exists());
}

#[tokio::test]
async fn undo_puts_back_the_files_as_they_were_before_the_rewind() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let request = Uuid::now_v7();

    restore(&rig, first, request, &["README.md", "new.txt"]).await;

    let reply = undo(&rig, request).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(read(&rig.repo, "README.md"), "turn two\n");
    assert_eq!(read(&rig.repo, "new.txt"), "made by the agent\n");
}

#[tokio::test]
async fn undo_is_refused_once_the_next_turn_has_started() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let request = Uuid::now_v7();

    restore(&rig, first, request, &["new.txt"]).await;
    turn(&rig, |repo| write(repo, "later.txt", "x")).await;

    let reply = undo(&rig, request).await;

    assert_eq!(reply.status, 409);
    assert_eq!(error_code(&reply), "checkpoint_unavailable");
    assert!(!rig.repo.join("new.txt").exists(), "nothing was put back");
}

#[tokio::test]
async fn a_resent_restore_returns_the_first_result_without_running_twice() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let request = Uuid::now_v7();

    restore(&rig, first, request, &["README.md"]).await;
    write(&rig.repo, "README.md", "typed after the rewind\n");

    let again = restore(&rig, first, request, &["README.md"]).await;

    assert_eq!(again.status, 200, "{}", again.body);
    assert_eq!(read(&rig.repo, "README.md"), "typed after the rewind\n");
}

#[tokio::test]
async fn restore_never_moves_head_the_index_or_a_branch() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let head = git(&rig.repo, &["rev-parse", "HEAD"]);
    let git_dir = digest(&rig.repo.join(".git"));

    restore(&rig, first, Uuid::now_v7(), &["README.md", "new.txt"]).await;

    assert_eq!(git(&rig.repo, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&rig.repo, &["branch", "--list"]), "* main");
    assert_eq!(
        digest(&rig.repo.join(".git")),
        git_dir,
        "index and refs untouched"
    );
}

#[tokio::test]
async fn a_folder_that_is_gone_refuses_the_restore() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;

    std::fs::remove_dir_all(&rig.repo).unwrap();

    let reply = restore(&rig, first, Uuid::now_v7(), &["README.md"]).await;

    assert_eq!(reply.status, 404, "{}", reply.body);
    assert_eq!(error_code(&reply), "path_not_found");
}

#[tokio::test]
async fn a_file_whose_saved_content_was_pruned_is_listed_and_blocks_the_restore() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let blob = git(&rig.repo, &["rev-parse", "HEAD:README.md"]);
    let (first, _) = two_turns(&rig).await;
    let object = rig
        .repo
        .join(".git/objects")
        .join(&blob[..2])
        .join(&blob[2..]);

    std::fs::remove_file(object).unwrap();

    let dry = preview(&rig, first).await;

    assert_eq!(
        files(&dry)[0],
        ("README.md".into(), "write".into(), "unavailable".into())
    );

    let reply = restore(&rig, first, Uuid::now_v7(), &["README.md", "new.txt"]).await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(error_code(&reply), "checkpoint_unavailable");
    assert!(
        rig.repo.join("new.txt").exists(),
        "no partial restore is written"
    );
}

#[tokio::test]
async fn a_path_outside_the_dry_run_list_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let reply = restore(&rig, first, Uuid::now_v7(), &["../outside.txt"]).await;
    let value: Value = reply.value();

    assert_eq!(reply.status, 400, "{value}");
}
