#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::pull_request_detail::{PrDetail, PrPatchReply};
use markhor_contract::pull_request_facts::PrSection;

use support::pull_requests::{HEAD, NEXT_HEAD, PrWorld, view_json};

fn patch_path(head: &str) -> String {
    format!("/12/patch?path=src%2Ff0.ts&head={head}")
}

#[tokio::test]
async fn a_push_while_the_diff_is_read_never_labels_the_old_diff_with_the_new_head() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("push-on-diff-12", &view_json(12, NEXT_HEAD));

    let detail: PrDetail = world.get("/12?refresh=1").await.json();

    assert_eq!(detail.header.head_sha, NEXT_HEAD);
    assert!(
        matches!(&detail.files, PrSection::Ready(files) if files.head_sha == NEXT_HEAD),
        "files are not for the new head: {:?}",
        detail.files
    );
    assert!(
        world.calls_of("gh pr diff") >= 2,
        "the diff was not read again"
    );
}

#[tokio::test]
async fn a_patch_is_never_served_from_the_diff_of_another_head() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.get("/12").await;
    world.write("view-12.json", &view_json(12, NEXT_HEAD));

    let reply = world.get(&patch_path(NEXT_HEAD)).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let patch: PrPatchReply = reply.json();

    assert_eq!(patch.head_sha, NEXT_HEAD);
    assert_eq!(
        world.calls_of("gh pr diff"),
        2,
        "the old head's diff was reused"
    );
}

#[tokio::test]
async fn a_head_that_keeps_moving_during_the_diff_read_is_pr_head_moved() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("flip-head-12", &format!("{HEAD} {NEXT_HEAD}\n"));

    let reply = world.get(&patch_path(HEAD)).await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(reply.value()["error"], "pr_head_moved");
}

#[tokio::test]
async fn a_head_that_keeps_moving_fails_only_the_files_section() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("flip-head-12", &format!("{HEAD} {NEXT_HEAD}\n"));

    let detail: PrDetail = world.get("/12?refresh=1").await.json();

    assert!(
        matches!(detail.files, PrSection::Failed(_)),
        "{:?}",
        detail.files
    );
}

#[tokio::test]
async fn a_patch_asked_for_a_head_the_pr_no_longer_has_is_pr_head_moved() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.get("/12").await;
    world.write("view-12.json", &view_json(12, NEXT_HEAD));
    world.get("/12?refresh=1").await;

    let reply = world.get(&patch_path(HEAD)).await;

    assert_eq!(reply.status, 409, "{}", reply.body);
}
