#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::git::{DIFF_FILE_CAP, DIFF_FILE_PATCH_CAP_BYTES};
use serde_json::json;

use support::checkpoint::{digest, rig, turn, two_turns, write};
use support::turn_diff::{diff_ok, file, patch_of, paths, turn_diff, turns};
use support::workspace::{error_code, git};

#[tokio::test]
async fn each_finished_turn_lists_its_totals_from_stored_rows() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, second) = two_turns(&rig).await;
    let rows = turns(&rig).await;

    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["run_id"], json!(first.to_string()));
    assert_eq!(rows[1]["run_id"], json!(second.to_string()));
    assert_eq!(
        (rows[0]["number"].clone(), rows[0]["prompt"].clone()),
        (json!(1), json!("go"))
    );
    assert_eq!(
        (rows[0]["state"].clone(), rows[0]["files"].clone()),
        (json!("ready"), json!(2))
    );
    assert_eq!(rows[1]["files"], json!(1));
}

#[tokio::test]
async fn a_turn_diff_is_its_start_tree_against_its_end_tree() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, second) = two_turns(&rig).await;
    let before = digest(&rig.repo);
    let one = diff_ok(&rig, first, "end").await;

    assert_eq!(paths(&one), ["README.md", "new.txt"]);
    assert_eq!(
        patch_of(&rig, first, "end", "README.md").await["text"],
        "@@ -1 +1 @@\n-hello\n+turn one\n"
    );
    assert_eq!(file(&one, "new.txt")["status"], "added");
    assert_eq!(
        patch_of(&rig, first, "end", "new.txt").await["text"],
        "@@ -0,0 +1 @@\n+made by the agent\n",
        "an untracked file the agent made shows as added with content"
    );
    assert_eq!(
        patch_of(&rig, second, "end", "README.md").await["text"],
        "@@ -1 +1 @@\n-turn one\n+turn two\n"
    );
    assert_eq!(
        (one["total_files"].clone(), one["additions"].clone()),
        (json!(2), json!(2))
    );
    assert_eq!(digest(&rig.repo), before, "reading a turn writes nothing");
}

#[tokio::test]
async fn binary_and_too_large_files_read_as_in_the_chat_diff() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| {
        std::fs::write(repo.join("logo.png"), b"\x89PNG\0\0\0binary").unwrap();
        write(
            repo,
            "big.txt",
            &"x".repeat(DIFF_FILE_PATCH_CAP_BYTES as usize + 10),
        );
    })
    .await;
    let diff = diff_ok(&rig, run, "end").await;

    assert_eq!(file(&diff, "logo.png")["binary"], json!(true));
    assert_eq!(file(&diff, "logo.png")["additions"], json!(null));
    assert_eq!(file(&diff, "big.txt")["too_large"], json!(true));
    assert_eq!(
        patch_of(&rig, run, "end", "logo.png").await,
        json!({ "kind": "binary" })
    );
    assert_eq!(
        patch_of(&rig, run, "end", "big.txt").await["kind"],
        "too_large"
    );
}

#[tokio::test]
async fn a_huge_turn_shows_the_first_files_and_still_counts_all_of_them() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| {
        for index in 0..=DIFF_FILE_CAP {
            write(repo, &format!("f{index:04}.txt"), "x\n");
        }
    })
    .await;
    let diff = diff_ok(&rig, run, "end").await;

    assert_eq!(diff["files"].as_array().unwrap().len(), DIFF_FILE_CAP);
    assert_eq!(diff["total_files"], json!(DIFF_FILE_CAP + 1));
    assert_eq!(diff["truncated"], json!(true));
}

#[tokio::test]
async fn a_turn_that_commits_lists_its_changes_and_says_head_moved() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| {
        write(repo, "feature.txt", "done\n");
        git(repo, &["add", "-A"]);
        git(repo, &["commit", "-q", "-m", "agent commit"]);
    })
    .await;
    let diff = diff_ok(&rig, run, "end").await;
    let row = &turns(&rig).await[0];

    assert_eq!(paths(&diff), ["feature.txt"]);
    assert_eq!(
        diff["head_moved"]["to"],
        json!(git(&rig.repo, &["rev-parse", "HEAD"]))
    );
    assert_eq!(row["head_moved"], diff["head_moved"]);
}

#[tokio::test]
async fn unknown_turns_and_bad_ends_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, _) = two_turns(&rig).await;
    let missing = turn_diff(&rig, markhor_contract::ids::RunId::new_v7(), "end").await;
    let garbage = turn_diff(&rig, first, "tomorrow").await;

    assert_eq!(error_code(&missing), "not_found");
    assert_eq!(garbage.status, 400, "{}", garbage.body);
}
