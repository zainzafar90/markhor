#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Point, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use serde_json::json;

use support::checkpoint::{digest, latest_start, rig, turn, two_turns, write};
use support::control::reached;
use support::flow::{send_new, wait_status};
use support::turn_diff::{diff_ok, patch_of, paths, turn_diff, turns, update};
use support::workspace::error_code;

#[tokio::test]
async fn a_range_runs_from_the_first_start_to_the_last_end() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let (first, second) = two_turns(&rig).await;
    let range = diff_ok(&rig, first, &second.to_string()).await;

    assert_eq!(paths(&range), ["README.md", "new.txt"]);
    assert_eq!(
        patch_of(&rig, first, &second.to_string(), "README.md").await["text"],
        "@@ -1 +1 @@\n-hello\n+turn two\n"
    );
    assert_eq!(
        range["until"],
        json!({ "kind": "run", "run_id": second.to_string() })
    );

    let backwards = turn_diff(&rig, second, &first.to_string()).await;

    assert_eq!(backwards.status, 400, "{}", backwards.body);
}

#[tokio::test]
async fn a_pruned_turn_keeps_its_row_totals_and_says_no_longer_kept() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "a.txt", "1\n")).await;

    update(
        dir.path(),
        "UPDATE checkpoints SET status = 'dropped', tree_id = NULL WHERE run_id = ?1 AND kind = 'start'",
        run,
    );

    let row = &turns(&rig).await[0];
    let reply = turn_diff(&rig, run, "end").await;

    assert_eq!(
        (row["state"].clone(), row["files"].clone()),
        (json!("dropped"), json!(1))
    );
    assert_eq!(error_code(&reply), "checkpoint_unavailable");
    assert!(reply.body.contains("No longer kept"), "{}", reply.body);
}

#[tokio::test]
async fn a_turn_with_no_saved_start_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "a.txt", "1\n")).await;

    update(
        dir.path(),
        "UPDATE checkpoints SET status = 'missing', reason = 'not_git', tree_id = NULL
         WHERE run_id = ?1 AND kind = 'start'",
        run,
    );

    let row = &turns(&rig).await[0];

    assert_eq!(
        (row["state"].clone(), row["reason"].clone()),
        (json!("not_saved"), json!("not_git"))
    );
    assert_eq!(
        error_code(&turn_diff(&rig, run, "end").await),
        "checkpoint_unavailable"
    );
}

#[tokio::test]
async fn an_end_made_from_the_next_start_is_flagged_as_a_stand_in() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "a.txt", "1\n")).await;

    update(
        dir.path(),
        "UPDATE checkpoints SET standin = 1 WHERE run_id = ?1 AND kind = 'end'",
        run,
    );

    assert_eq!(turns(&rig).await[0]["state"], json!("stand_in"));
    assert_eq!(diff_ok(&rig, run, "end").await["stands_in"], json!(true));
}

#[tokio::test]
async fn so_far_reads_the_folder_now_and_a_running_turn_has_no_end_yet() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let script = Script::new()
        .session()
        .text("working")
        .barrier(Point::MidStream)
        .end(TurnEndStatus::Completed, None);

    rig.adapter.push_script(script);
    rig.barriers.arm(Point::MidStream);

    let command = send_new(&rig.client, rig.chat, "go").await;

    reached(&rig.barriers, Point::MidStream).await;

    let run = latest_start(dir.path());

    write(&rig.repo, "live.txt", "written mid-turn\n");

    let before = digest(&rig.repo);
    let so_far = diff_ok(&rig, run, "now").await;
    let end = turn_diff(&rig, run, "end").await;

    assert_eq!(paths(&so_far), ["live.txt"]);
    assert_eq!(so_far["until"], json!({ "kind": "now" }));
    assert_eq!(turns(&rig).await[0]["state"], json!("running"));
    assert_eq!(end.status, 400, "{}", end.body);
    assert_eq!(
        digest(&rig.repo),
        before,
        "so far leaves the checkout alone"
    );

    rig.barriers.release(Point::MidStream);
    wait_status(&rig.client, rig.chat, command, CommandStatus::Completed).await;
}
