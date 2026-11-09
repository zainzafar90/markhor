#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::pull_request_conversation::PrReactionCount;
use markhor_contract::pull_request_detail::PrDetail;
use markhor_contract::pull_request_facts::PrSection;
use markhor_contract::pull_request_write::PrReaction;
use serde_json::{Value, json};

use support::pr_writes::write_body;
use support::pull_requests::{HEAD, PrWorld};

fn groups(content: &str, total: u32, mine: bool) -> Value {
    json!([{ "content": content, "viewerHasReacted": mine, "reactors": { "totalCount": total } }])
}

/* recorded gh reaction groups */
fn conversation_json() -> String {
    let node = |id: u64, kind: &str| {
        json!({
            "databaseId": id, "author": { "login": "reviewer", "__typename": "User" },
            "body": "text", "createdAt": "2026-10-26T08:30:00Z", "submittedAt": "2026-10-26T08:30:00Z",
            "state": "COMMENTED", "url": "https://github.com/zain/site/pull/12#x",
            "reactionGroups": groups(kind, 2, kind == "HEART"),
        })
    };

    json!({ "data": { "repository": { "pullRequest": {
        "reactionGroups": groups("ROCKET", 1, true),
        "comments": { "totalCount": 1, "nodes": [node(4001, "EYES")] },
        "reviews": { "totalCount": 1, "nodes": [node(7001, "HEART")] },
        "reviewThreads": { "totalCount": 0, "nodes": [] },
    } } } })
    .to_string()
}

async fn send(world: &PrWorld, write: Value) -> support::client::HttpReply {
    world.send_write(&write_body(12, HEAD, write)).await
}

async fn world() -> PrWorld {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("graphql-threads.json", &conversation_json());

    world
}

#[tokio::test]
async fn the_conversation_reports_counts_and_my_own_state_on_every_kind() {
    let world = world().await;
    let detail: PrDetail = world.get("/12").await.json();
    let PrSection::Ready(conversation) = detail.conversation else {
        panic!("the conversation did not read");
    };
    let count = |content, count, mine| {
        vec![PrReactionCount {
            content,
            count,
            mine,
        }]
    };

    assert_eq!(
        conversation.body_reactions,
        count(PrReaction::Rocket, 1, true)
    );
    assert_eq!(
        conversation.comments[0].reactions,
        count(PrReaction::Eyes, 2, false)
    );
    assert_eq!(
        conversation.reviews[0].reactions,
        count(PrReaction::Heart, 2, true)
    );
}

#[tokio::test]
async fn a_reaction_on_a_review_is_added_then_removed_through_the_host_id() {
    let world = world().await;
    let subject = json!({ "kind": "review", "id": "7001" });
    let on = send(
        &world,
        json!({ "kind": "reaction", "subject": subject, "content": "heart", "on": true }),
    )
    .await;
    let off = send(
        &world,
        json!({ "kind": "reaction", "subject": subject, "content": "heart", "on": false }),
    )
    .await;

    assert_eq!(on.status, 200, "{}", on.body);
    assert_eq!(off.status, 200, "{}", off.body);
    assert_eq!(
        world.writes(),
        vec![
            "gh api repos/zain/site/pulls/12/reviews/7001 --jq .node_id",
            "gh api graphql --input -",
            "gh api repos/zain/site/pulls/12/reviews/7001 --jq .node_id",
            "gh api graphql --input -",
        ]
    );

    let sent: Value = serde_json::from_str(&world.stdin(2)).unwrap();
    let removed: Value = serde_json::from_str(&world.stdin(4)).unwrap();

    assert!(sent["query"].as_str().unwrap().contains("addReaction("));
    assert!(
        removed["query"]
            .as_str()
            .unwrap()
            .contains("removeReaction(")
    );
    assert_eq!(
        removed["variables"],
        json!({ "subject": "NODE_7001", "content": "HEART" })
    );
}

#[tokio::test]
async fn the_body_and_an_issue_comment_find_their_own_host_ids() {
    let world = world().await;
    let body = json!({ "kind": "reaction", "subject": { "kind": "body" }, "content": "rocket", "on": false });
    let comment = json!({ "kind": "reaction", "subject": { "kind": "comment", "id": "4001" }, "content": "eyes", "on": true });

    assert_eq!(send(&world, body).await.status, 200);
    assert_eq!(send(&world, comment).await.status, 200);

    let writes = world.writes();

    assert_eq!(writes[0], "gh api repos/zain/site/pulls/12 --jq .node_id");
    assert_eq!(
        writes[2],
        "gh api repos/zain/site/issues/comments/4001 --jq .node_id"
    );
}

#[tokio::test]
async fn a_stranger_or_a_hostile_id_is_refused_before_gh() {
    let world = world().await;
    let stranger = json!({ "kind": "reaction", "subject": { "kind": "review", "id": "9999" }, "content": "eyes", "on": true });
    let hostile = json!({ "kind": "reaction", "subject": { "kind": "comment", "id": "1/../x" }, "content": "eyes", "on": true });

    assert_eq!(send(&world, stranger).await.status, 404);
    assert_eq!(send(&world, hostile).await.status, 400);
    assert!(world.writes().is_empty());
}
