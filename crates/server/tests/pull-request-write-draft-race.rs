#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_contract::pull_request_draft::PrDraftList;
use serde_json::json;

use support::pr_writes::{draft_body, write_with_revision};
use support::pull_requests::{HEAD, PrWorld};

async fn list(world: &PrWorld) -> PrDraftList {
    world.drafts(12).await.json()
}

async fn texts(world: &PrWorld) -> Vec<String> {
    list(world)
        .await
        .drafts
        .into_iter()
        .map(|each| each.draft.text)
        .collect()
}

/* a send of "text", made from the draft revision the page held, while another save lands */
async fn send_while_saving(first: &str, other_save: &str) -> (PrWorld, u16) {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("write-latency", "1.5");
    world
        .put_draft(12, &draft_body("comment", None, first))
        .await;

    let revision = list(&world).await.drafts[0].revision;
    let request = write_with_revision(
        12,
        HEAD,
        json!({ "kind": "comment", "body": first }),
        revision,
    );
    let status = {
        let send = world.send_write(&request);
        let other_device = async {
            tokio::time::sleep(Duration::from_millis(500)).await;
            world
                .put_draft(12, &draft_body("comment", None, other_save))
                .await
        };
        let (sent, _) = tokio::join!(send, other_device);

        sent.status
    };

    (world, status)
}

#[tokio::test]
async fn a_draft_saved_while_gh_runs_survives_the_send_of_the_older_text() {
    let (world, status) = send_while_saving("older", "newer").await;

    assert_eq!(status, 200);
    assert_eq!(texts(&world).await, ["newer"]);
}

#[tokio::test]
async fn a_newer_save_of_the_same_words_is_not_the_revision_that_was_sent() {
    let (world, status) = send_while_saving("same words", "same words").await;

    assert_eq!(status, 200);
    assert_eq!(texts(&world).await, ["same words"]);
}

#[tokio::test]
async fn the_revision_that_was_sent_is_dropped_by_the_server() {
    let world = PrWorld::start().await;

    world.seed(12);
    world
        .put_draft(12, &draft_body("comment", None, "  sent  "))
        .await;

    let revision = list(&world).await.drafts[0].revision;
    let sent = world
        .send_write(&write_with_revision(
            12,
            HEAD,
            json!({ "kind": "comment", "body": "sent" }),
            revision,
        ))
        .await;

    assert_eq!(sent.status, 200, "{}", sent.body);
    assert!(texts(&world).await.is_empty());
}

#[tokio::test]
async fn a_send_that_names_no_revision_leaves_every_draft_alone() {
    let world = PrWorld::start().await;

    world.seed(12);
    world
        .put_draft(12, &draft_body("comment", None, "keep"))
        .await;

    let sent = world
        .send_write(&support::pr_writes::write_body(
            12,
            HEAD,
            json!({ "kind": "comment", "body": "keep" }),
        ))
        .await;

    assert_eq!(sent.status, 200, "{}", sent.body);
    assert_eq!(texts(&world).await, ["keep"]);
}

#[tokio::test]
async fn a_recreated_draft_never_inherits_the_revision_of_the_one_deleted() {
    let world = PrWorld::start().await;

    world.seed(12);
    world
        .put_draft(12, &draft_body("comment", None, "first"))
        .await;

    let old = list(&world).await.drafts[0].revision;

    world.discard_draft(12, &json!({ "kind": "comment" })).await;
    world
        .put_draft(12, &draft_body("comment", None, "replacement"))
        .await;

    let sent = world
        .send_write(&write_with_revision(
            12,
            HEAD,
            json!({ "kind": "comment", "body": "first" }),
            old,
        ))
        .await;

    assert_eq!(sent.status, 200, "{}", sent.body);
    assert_eq!(texts(&world).await, ["replacement"]);
    assert_ne!(list(&world).await.drafts[0].revision, old);
}
