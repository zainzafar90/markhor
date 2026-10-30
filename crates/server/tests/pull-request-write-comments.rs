#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::event::Event;
use markhor_contract::pull_request_facts::PrPart;
use markhor_contract::pull_request_write::PrWriteReply;
use serde_json::json;

use support::flow::journal;
use support::pr_writes::write_body;
use support::pull_requests::{HEAD, NEXT_HEAD, PrWorld};

const HOSTILE: &str = "it's \"quoted\" $(touch pwned) `id` ; rm -rf /\n--flag\n-- -x\n";

async fn comment(world: &PrWorld, text: &str) -> support::client::HttpReply {
    world
        .send_write(&write_body(
            12,
            HEAD,
            json!({ "kind": "comment", "body": text }),
        ))
        .await
}

#[tokio::test]
async fn a_comment_body_goes_to_gh_on_stdin_and_never_in_argv() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = comment(&world, "Thanks, fixed.").await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let done: PrWriteReply = reply.json();

    assert_eq!((done.number, done.head.as_str()), (12, HEAD));
    assert_eq!(done.changed, vec![PrPart::Conversation]);
    assert_eq!(
        world.writes(),
        vec!["gh pr comment 12 --body-file - --repo zain/site"]
    );
    assert_eq!(world.stdin(1), "Thanks, fixed.");
}

#[tokio::test]
async fn hostile_comment_text_reaches_gh_as_data_and_runs_nothing() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = comment(&world, HOSTILE).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(world.stdin(1), HOSTILE);
    assert_eq!(
        world.writes(),
        vec!["gh pr comment 12 --body-file - --repo zain/site"]
    );
    assert!(!world.world.repo.join("pwned").exists());
    assert!(!world.gh().calls().contains("touch"));
}

#[tokio::test]
async fn a_moved_head_is_pr_head_moved_and_gh_is_never_asked_to_write() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = world
        .send_write(&write_body(
            12,
            NEXT_HEAD,
            json!({ "kind": "comment", "body": "late" }),
        ))
        .await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(reply.value()["error"], json!("pr_head_moved"));
    assert!(world.writes().is_empty());
}

#[tokio::test]
async fn a_write_that_outlives_the_deadline_is_an_unknown_outcome_with_one_call() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("write-latency", "20");

    let reply = world
        .send_write_patient(&write_body(
            12,
            HEAD,
            json!({ "kind": "comment", "body": "slow" }),
        ))
        .await;

    assert_eq!(reply.status, 504, "{}", reply.body);
    assert_eq!(reply.value()["error"], json!("gh_timeout"));
    assert!(reply.body.contains("unknown"), "{}", reply.body);
    assert_eq!(
        world.writes().len(),
        1,
        "a timed-out write is never retried"
    );
}

#[tokio::test]
async fn an_empty_comment_is_refused_before_gh_runs() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = comment(&world, "  \n ").await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert!(world.writes().is_empty());
    assert_eq!(world.calls_of("pr view"), 0, "validation comes first");
}

#[tokio::test]
async fn a_refusal_from_gh_is_classified_and_keeps_its_text_out_of_the_reply() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write(
        "fail-write-comment",
        "gh: Bad credentials (HTTP 401) ghp_SECRETTOKEN123456",
    );

    let reply = comment(&world, "hello").await;

    assert_eq!(reply.status, 422, "{}", reply.body);
    assert_eq!(reply.value()["error"], json!("gh_logged_out"));
    assert!(!reply.body.contains("ghp_SECRET"), "{}", reply.body);
    assert_eq!(world.writes().len(), 1);
}

#[tokio::test]
async fn a_comment_announces_only_the_conversation_and_the_next_read_is_fresh() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.get("/12").await;

    assert_eq!(world.calls_of("pr view 12"), 2);
    assert_eq!(comment(&world, "hi").await.status, 200);

    let events = journal(&world.world.binary.client).await;
    let updated: Vec<_> = events
        .iter()
        .filter_map(|event| match &event.event {
            Event::PrUpdated(each) => Some(each),
            _ => None,
        })
        .collect();

    assert_eq!(updated.len(), 1);
    assert_eq!(updated[0].parts, vec![PrPart::Conversation]);
    assert_eq!(
        (updated[0].repo.as_str(), updated[0].number),
        ("zain/site", 12)
    );

    let before = world.calls_of("api graphql");

    world.get("/12").await;

    assert!(
        world.calls_of("api graphql") > before,
        "the cache was dropped"
    );
}
