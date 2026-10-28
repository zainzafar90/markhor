#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};

use support::pr_writes::write_body;
use support::pull_requests::{HEAD, PrWorld};

async fn send(world: &PrWorld, write: Value) -> support::client::HttpReply {
    world.send_write(&write_body(12, HEAD, write)).await
}

fn review(verdict: &str, summary: Value, comments: Value) -> Value {
    json!({ "kind": "review", "verdict": verdict, "summary": summary, "comments": comments })
}

#[tokio::test]
async fn a_review_is_one_gh_call_pinned_to_the_shown_head_with_every_line_comment() {
    let world = PrWorld::start().await;

    world.seed(12);

    let comments = json!([
        { "path": "src/a.ts", "line": 18, "start_line": null, "side": "right", "body": "one" },
        { "path": "src/a.ts", "line": 40, "start_line": 36, "side": "left", "body": "two" },
        { "path": "src/b.ts", "line": 3, "start_line": null, "side": "right", "body": "$(three)" },
    ]);
    let reply = send(
        &world,
        review("request_changes", json!("Fix these."), comments),
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        world.writes(),
        vec!["gh api repos/zain/site/pulls/12/reviews --method POST --input -"]
    );

    let sent: Value = serde_json::from_str(&world.stdin(1)).unwrap();

    assert_eq!(sent["commit_id"], json!(HEAD));
    assert_eq!(sent["event"], json!("REQUEST_CHANGES"));
    assert_eq!(sent["body"], json!("Fix these."));
    assert_eq!(sent["comments"].as_array().unwrap().len(), 3);
    assert_eq!(sent["comments"][0]["side"], json!("RIGHT"));
    assert_eq!(sent["comments"][1]["start_line"], json!(36));
    assert_eq!(sent["comments"][1]["start_side"], json!("LEFT"));
    assert_eq!(sent["comments"][2]["body"], json!("$(three)"));
}

#[tokio::test]
async fn an_approval_with_no_text_and_no_comments_is_allowed() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = send(&world, review("approve", json!(null), json!([]))).await;
    let sent: Value = serde_json::from_str(&world.stdin(1)).unwrap();

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(sent["event"], json!("APPROVE"));
    assert!(sent.get("comments").is_none_or(|each| each == &json!([])));
}

#[tokio::test]
async fn a_comment_review_with_no_text_and_no_comments_is_refused_before_gh() {
    let world = PrWorld::start().await;

    world.seed(12);

    for verdict in ["comment", "request_changes"] {
        let reply = send(&world, review(verdict, json!("  "), json!([]))).await;

        assert_eq!(reply.status, 400, "{verdict}: {}", reply.body);
    }

    assert!(world.writes().is_empty());
}

#[tokio::test]
async fn a_review_with_more_than_fifty_line_comments_is_refused() {
    let world = PrWorld::start().await;

    world.seed(12);

    let many: Vec<Value> = (1..=51)
        .map(|line| json!({ "path": "a", "line": line, "start_line": null, "side": "right", "body": "x" }))
        .collect();
    let reply = send(&world, review("comment", json!(null), json!(many))).await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert!(world.writes().is_empty());
}

#[tokio::test]
async fn a_line_range_that_ends_before_it_starts_is_refused() {
    let world = PrWorld::start().await;

    world.seed(12);

    let bad = json!([{ "path": "a", "line": 3, "start_line": 9, "side": "right", "body": "x" }]);
    let reply = send(&world, review("comment", json!(null), bad)).await;

    assert_eq!(reply.status, 400, "{}", reply.body);
}

#[tokio::test]
async fn reply_resolve_and_unresolve_send_the_thread_id_as_graphql_data() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = send(
        &world,
        json!({ "kind": "reply", "thread_id": "PRRT_1", "body": "Done \"now\"" }),
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    for resolved in [true, false] {
        let each = send(
            &world,
            json!({ "kind": "resolve", "thread_id": "PRRT_1", "resolved": resolved }),
        )
        .await;

        assert_eq!(each.status, 200, "{}", each.body);
    }

    assert_eq!(world.writes(), vec!["gh api graphql --input -"; 3]);

    let sent: Vec<Value> = (1..=3)
        .map(|nth| serde_json::from_str(&world.stdin(nth)).unwrap())
        .collect();

    assert!(
        sent[0]["query"]
            .as_str()
            .unwrap()
            .contains("addPullRequestReviewThreadReply")
    );
    assert_eq!(sent[0]["variables"]["body"], json!("Done \"now\""));
    assert!(
        sent[1]["query"]
            .as_str()
            .unwrap()
            .contains("resolveReviewThread")
    );
    assert!(
        sent[2]["query"]
            .as_str()
            .unwrap()
            .contains("unresolveReviewThread")
    );
    assert!(
        sent.iter()
            .all(|each| each["variables"]["thread"] == json!("PRRT_1"))
    );
}

#[tokio::test]
async fn a_thread_id_that_is_not_an_id_is_refused_before_gh() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = send(
        &world,
        json!({ "kind": "resolve", "thread_id": "x\"){a}", "resolved": true }),
    )
    .await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert!(world.writes().is_empty());
}

#[tokio::test]
async fn a_thread_of_another_pull_request_is_refused_before_gh() {
    let world = PrWorld::start().await;

    world.seed(12);

    for write in [
        json!({ "kind": "reply", "thread_id": "PRRT_other", "body": "x" }),
        json!({ "kind": "resolve", "thread_id": "PRRT_other", "resolved": true }),
    ] {
        let reply = send(&world, write).await;

        assert_eq!(reply.status, 404, "{}", reply.body);
    }

    assert!(world.writes().is_empty());
}
