#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use serde_json::json;
use zenro_contract::pull_request_draft::PrDraftList;

use support::pr_writes::{draft_body, write_body};
use support::pull_requests::{HEAD, PrWorld};

async fn texts(world: &PrWorld) -> Vec<String> {
    let list: PrDraftList = world.drafts(12).await.json();

    list.drafts
        .into_iter()
        .map(|each| each.draft.text)
        .collect()
}

#[tokio::test]
async fn a_draft_saved_while_gh_runs_survives_the_send_of_the_older_text() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("write-latency", "1.5");
    world
        .put_draft(12, &draft_body("comment", None, "older"))
        .await;

    let request = write_body(12, HEAD, json!({ "kind": "comment", "body": "older" }));
    let send = world.send_write(&request);
    let other_device = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        world
            .put_draft(12, &draft_body("comment", None, "newer"))
            .await
    };
    let (sent, saved) = tokio::join!(send, other_device);

    assert_eq!(sent.status, 200, "{}", sent.body);
    assert_eq!(saved.status, 200, "{}", saved.body);
    assert_eq!(texts(&world).await, ["newer"]);
}

#[tokio::test]
async fn the_draft_that_was_sent_is_dropped_by_the_server() {
    let world = PrWorld::start().await;

    world.seed(12);
    world
        .put_draft(12, &draft_body("comment", None, "  sent  "))
        .await;

    let sent = world
        .send_write(&write_body(
            12,
            HEAD,
            json!({ "kind": "comment", "body": "sent" }),
        ))
        .await;

    assert_eq!(sent.status, 200, "{}", sent.body);
    assert!(texts(&world).await.is_empty());
}

#[tokio::test]
async fn a_newer_save_of_the_same_words_is_not_the_draft_that_was_sent() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("write-latency", "1.5");
    world
        .put_draft(12, &draft_body("comment", None, "same words"))
        .await;

    let request = write_body(12, HEAD, json!({ "kind": "comment", "body": "same words" }));
    let send = world.send_write(&request);
    let other_device = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        world
            .put_draft(12, &draft_body("comment", None, "same words"))
            .await
    };
    let (sent, _) = tokio::join!(send, other_device);

    assert_eq!(sent.status, 200, "{}", sent.body);
    assert_eq!(texts(&world).await, ["same words"]);
}
