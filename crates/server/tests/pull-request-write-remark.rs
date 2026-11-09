#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::pull_request_detail::PrDetail;
use serde_json::{Value, json};

use support::pr_writes::write_body;
use support::pull_requests::{HEAD, PrWorld};

async fn send(world: &PrWorld, write: Value) -> support::client::HttpReply {
    world.send_write(&write_body(12, HEAD, write)).await
}

#[tokio::test]
async fn a_reaction_on_a_review_comment_posts_the_host_name() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = send(
        &world,
        json!({ "kind": "react", "comment_id": "5001", "content": "thumbs_up" }),
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        world.writes(),
        vec!["gh api repos/zain/site/pulls/comments/5001/reactions --method POST --input -"]
    );
    assert_eq!(
        serde_json::from_str::<Value>(&world.stdin(1)).unwrap(),
        json!({ "content": "+1" })
    );
}

#[tokio::test]
async fn an_edit_patches_the_review_comment_with_the_new_body_on_stdin() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = send(
        &world,
        json!({ "kind": "edit_comment", "comment_id": "5001", "body": "Fixed \"now\"" }),
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        world.writes(),
        vec!["gh api repos/zain/site/pulls/comments/5001 --method PATCH --input -"]
    );
    assert_eq!(
        serde_json::from_str::<Value>(&world.stdin(1)).unwrap(),
        json!({ "body": "Fixed \"now\"" })
    );
}

#[tokio::test]
async fn a_comment_of_another_pull_request_or_a_bad_id_is_refused_before_gh() {
    let world = PrWorld::start().await;

    world.seed(12);

    let stranger = send(
        &world,
        json!({ "kind": "edit_comment", "comment_id": "9999", "body": "x" }),
    )
    .await;
    let hostile = send(
        &world,
        json!({ "kind": "react", "comment_id": "1/../../x", "content": "eyes" }),
    )
    .await;

    assert_eq!(stranger.status, 404, "{}", stranger.body);
    assert_eq!(hostile.status, 400, "{}", hostile.body);
    assert!(world.writes().is_empty());
}

#[tokio::test]
async fn auto_merge_runs_pinned_to_the_head_and_turning_it_off_is_its_own_call() {
    let world = PrWorld::start().await;

    world.seed(12);

    let on = send(
        &world,
        json!({ "kind": "auto_merge", "enabled": true, "method": "squash" }),
    )
    .await;
    let off = send(
        &world,
        json!({ "kind": "auto_merge", "enabled": false, "method": null }),
    )
    .await;

    assert_eq!(on.status, 200, "{}", on.body);
    assert_eq!(off.status, 200, "{}", off.body);
    assert_eq!(
        world.writes(),
        vec![
            format!("gh pr merge 12 --auto --squash --match-head-commit {HEAD} --repo zain/site"),
            "gh pr merge 12 --disable-auto --repo zain/site".to_owned(),
        ]
    );
}

#[tokio::test]
async fn the_detail_header_reports_whether_auto_merge_is_on() {
    let world = PrWorld::start().await;

    world.seed(12);

    let before: PrDetail = world.get("/12").await.json();

    send(
        &world,
        json!({ "kind": "auto_merge", "enabled": true, "method": "squash" }),
    )
    .await;

    let on: PrDetail = world.get("/12").await.json();

    assert!(!before.header.auto_merge);
    assert!(on.header.auto_merge);
}

#[tokio::test]
async fn auto_merge_with_a_method_the_repo_forbids_is_refused() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = send(
        &world,
        json!({ "kind": "auto_merge", "enabled": true, "method": "merge" }),
    )
    .await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert!(world.writes().is_empty());
}
