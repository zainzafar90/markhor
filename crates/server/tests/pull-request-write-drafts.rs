#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::pull_request_draft::{PrDraftKind, PrDraftList};
use serde_json::json;

use support::pr_writes::{draft_body, write_body, write_with_revision};
use support::pull_requests::{HEAD, PrWorld};

async fn list(world: &PrWorld) -> PrDraftList {
    let reply = world.drafts(12).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

#[tokio::test]
async fn a_saved_draft_is_listed_under_the_prs_real_repo_name() {
    let world = PrWorld::start().await;

    world.seed(12);

    assert!(list(&world).await.drafts.is_empty());

    let saved = world
        .put_draft(12, &draft_body("comment", None, "half a thought"))
        .await;

    assert_eq!(saved.status, 200, "{}", saved.body);

    let drafts = list(&world).await;

    assert_eq!((drafts.repo.as_str(), drafts.number), ("zain/site", 12));
    assert_eq!(drafts.drafts.len(), 1);
    assert_eq!(drafts.drafts[0].draft.text, "half a thought");
}

#[tokio::test]
async fn saving_again_replaces_the_same_draft_and_replies_are_kept_per_thread() {
    let world = PrWorld::start().await;

    world.seed(12);
    world
        .put_draft(12, &draft_body("comment", None, "one"))
        .await;
    world
        .put_draft(12, &draft_body("comment", None, "two"))
        .await;
    world
        .put_draft(12, &draft_body("reply", Some("PRRT_1"), "a"))
        .await;
    world
        .put_draft(12, &draft_body("reply", Some("PRRT_2"), "b"))
        .await;

    let drafts = list(&world).await.drafts;
    let comment: Vec<_> = drafts
        .iter()
        .filter(|each| each.draft.kind == PrDraftKind::Comment)
        .collect();

    assert_eq!(drafts.len(), 3);
    assert_eq!(comment.len(), 1);
    assert_eq!(comment[0].draft.text, "two");
}

#[tokio::test]
async fn a_draft_survives_a_server_restart_and_a_second_reader_sees_it() {
    let mut world = PrWorld::start().await;

    world.seed(12);
    world
        .put_draft(12, &draft_body("comment", None, "keep me"))
        .await;
    world.restart().await;

    let (first, second) = tokio::join!(world.drafts(12), world.drafts(12));

    for reply in [first, second] {
        let drafts: PrDraftList = reply.json();

        assert_eq!(drafts.drafts[0].draft.text, "keep me");
    }
}

#[tokio::test]
async fn discard_removes_one_draft_and_leaves_the_others() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.put_draft(12, &draft_body("comment", None, "a")).await;
    world
        .put_draft(12, &draft_body("reply", Some("PRRT_1"), "b"))
        .await;

    let gone = world
        .discard_draft(12, &json!({ "kind": "reply", "thread_id": "PRRT_1" }))
        .await;
    let left: PrDraftList = gone.json();

    assert_eq!(gone.status, 200, "{}", gone.body);
    assert_eq!(left.drafts.len(), 1);
    assert_eq!(left.drafts[0].draft.kind, PrDraftKind::Comment);
}

#[tokio::test]
async fn a_sent_comment_drops_its_draft_and_other_drafts_stay() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.put_draft(12, &draft_body("comment", None, "x")).await;
    world
        .put_draft(12, &draft_body("reply", Some("PRRT_1"), "y"))
        .await;

    let revision = list(&world).await.drafts[0].revision;
    let sent = world
        .send_write(&write_with_revision(
            12,
            HEAD,
            json!({ "kind": "comment", "body": "x" }),
            revision,
        ))
        .await;
    let drafts = list(&world).await.drafts;

    assert_eq!(sent.status, 200, "{}", sent.body);
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].draft.kind, PrDraftKind::Reply);
}

#[tokio::test]
async fn a_failed_write_keeps_its_draft() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("fail-write", "error connecting to api.github.com");
    world
        .put_draft(12, &draft_body("comment", None, "keep"))
        .await;

    let sent = world
        .send_write(&write_body(
            12,
            HEAD,
            json!({ "kind": "comment", "body": "keep" }),
        ))
        .await;

    assert_ne!(sent.status, 200);
    assert_eq!(list(&world).await.drafts.len(), 1);
}
