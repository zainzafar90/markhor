#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::pr_writes::write_body;
use support::pull_requests::{HEAD, PrWorld};

/* the gh calls made after the log held `from` lines */
fn since(world: &PrWorld, from: usize) -> Vec<String> {
    world
        .gh()
        .calls()
        .lines()
        .skip(from)
        .map(str::to_owned)
        .collect()
}

fn logged(world: &PrWorld) -> usize {
    world.gh().calls().lines().count()
}

#[tokio::test]
async fn a_comment_costs_two_gh_calls_the_forced_head_read_and_the_write() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.get("/12").await;

    let from = logged(&world);
    let reply = world
        .send_write(&write_body(
            12,
            HEAD,
            json!({ "kind": "comment", "body": "hi" }),
        ))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let calls = since(&world, from);

    assert_eq!(calls.len(), 2, "{calls:?}");
    assert!(calls[0].starts_with("gh pr view 12"), "{calls:?}");
    assert!(calls[1].starts_with("gh pr comment 12"), "{calls:?}");
}

#[tokio::test]
async fn the_read_after_a_comment_asks_gh_only_for_the_conversation() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.get("/12").await;
    world
        .send_write(&write_body(
            12,
            HEAD,
            json!({ "kind": "comment", "body": "hi" }),
        ))
        .await;

    let from = logged(&world);
    let read = world.get("/12").await;

    assert_eq!(read.status, 200, "{}", read.body);

    let calls = since(&world, from);

    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(calls[0].contains("reviewThreads"), "{calls:?}");
}

#[tokio::test]
async fn a_moved_head_still_costs_only_the_forced_head_read() {
    let world = PrWorld::start().await;

    world.seed(12);

    let from = logged(&world);
    let reply = world
        .send_write(&write_body(
            12,
            "4a0d3b82c1e95f6b07d2f8e3c5b9a1d46e7f2b03",
            json!({ "kind": "comment", "body": "late" }),
        ))
        .await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(since(&world, from).len(), 1);
}

#[tokio::test]
async fn closing_a_pr_drops_the_header_so_the_next_read_shows_the_new_state() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.get("/12").await;
    world
        .send_write(&write_body(
            12,
            HEAD,
            json!({ "kind": "open", "open": false }),
        ))
        .await;

    let from = logged(&world);

    world.get("/12").await;

    assert!(
        since(&world, from)
            .iter()
            .any(|call| call.starts_with("gh pr view 12")),
        "the header cache must not outlive a close"
    );
}
