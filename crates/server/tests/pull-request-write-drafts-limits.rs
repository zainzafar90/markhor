#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::pull_request_draft::PrDraftList;
use serde_json::{Value, json};

use support::pr_writes::draft_body;
use support::pull_requests::{HEAD, PrWorld};

#[tokio::test]
async fn malformed_drafts_are_refused_and_store_nothing() {
    let world = PrWorld::start().await;

    world.seed(12);

    let long = "x".repeat(65_537);
    let mut bad: Vec<Value> = vec![
        draft_body("reply", None, "no thread"),
        draft_body("comment", Some("PRRT_1"), "thread on a comment"),
        draft_body("reply", Some("bad id!"), "bad thread"),
        draft_body("comment", None, &long),
    ];
    let mut with_head = draft_body("comment", None, "x");

    with_head["head"] = json!(HEAD);
    bad.push(with_head);

    for body in &bad {
        let reply = world.put_draft(12, body).await;

        assert_eq!(reply.status, 400, "{body}: {}", reply.body);
    }

    let kept: PrDraftList = world.drafts(12).await.json();

    assert!(kept.drafts.is_empty());
}

#[tokio::test]
async fn a_pr_holds_at_most_one_hundred_drafts() {
    let world = PrWorld::start().await;

    world.seed(12);

    for index in 0..100 {
        let id = format!("PRRT_{index}");
        let reply = world
            .put_draft(12, &draft_body("reply", Some(&id), "x"))
            .await;

        assert_eq!(reply.status, 200, "{index}: {}", reply.body);
    }

    let over = world
        .put_draft(12, &draft_body("reply", Some("PRRT_over"), "x"))
        .await;
    let again = world
        .put_draft(12, &draft_body("reply", Some("PRRT_5"), "edited"))
        .await;

    assert_eq!(over.status, 400, "{}", over.body);
    assert_eq!(again.status, 200, "an existing draft can still change");
}
