#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};

use support::pr_writes::write_body;
use support::pull_requests::{HEAD, PrWorld, view_json};

async fn send(world: &PrWorld, write: Value) -> support::client::HttpReply {
    world.send_write(&write_body(12, HEAD, write)).await
}

#[tokio::test]
async fn labels_put_the_live_set_with_the_change_applied() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = send(
        &world,
        json!({ "kind": "labels", "add": ["docs"], "remove": ["bug"] }),
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        world.writes(),
        vec!["gh api repos/zain/site/issues/12/labels --method PUT --input -"]
    );
    assert_eq!(world.stdin(1), json!({ "labels": ["docs"] }).to_string());
}

#[tokio::test]
async fn reviewers_post_to_add_and_delete_to_remove_and_never_the_author() {
    let world = PrWorld::start().await;

    world.seed(12);

    let add = send(
        &world,
        json!({ "kind": "reviewers", "logins": ["ada"], "on": true }),
    )
    .await;

    assert_eq!(add.status, 200, "{}", add.body);

    let gone = send(
        &world,
        json!({ "kind": "reviewers", "logins": ["ada"], "on": false }),
    )
    .await;

    assert_eq!(gone.status, 200, "{}", gone.body);
    assert_eq!(
        world.writes(),
        vec![
            "gh api repos/zain/site/pulls/12/requested_reviewers --method POST --input -",
            "gh api repos/zain/site/pulls/12/requested_reviewers --method DELETE --input -",
        ]
    );
    assert_eq!(world.stdin(1), json!({ "reviewers": ["ada"] }).to_string());

    let own = send(
        &world,
        json!({ "kind": "reviewers", "logins": ["zain"], "on": true }),
    )
    .await;

    assert_eq!(own.status, 400);
    assert_eq!(world.writes().len(), 2);
}

#[tokio::test]
async fn a_team_rides_in_the_same_call_as_team_reviewers() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = send(
        &world,
        json!({ "kind": "reviewers", "logins": [], "team_slugs": ["core"], "on": true }),
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        world.stdin(1),
        json!({ "reviewers": [], "team_reviewers": ["core"] }).to_string()
    );

    let bad = send(
        &world,
        json!({ "kind": "reviewers", "logins": [], "team_slugs": ["Core Team"], "on": true }),
    )
    .await;

    assert_eq!(bad.status, 400);
}

#[tokio::test]
async fn bad_names_never_reach_gh() {
    let world = PrWorld::start().await;

    world.seed(12);

    for write in [
        json!({ "kind": "labels", "add": ["a,b"], "remove": [] }),
        json!({ "kind": "labels", "add": [], "remove": [] }),
        json!({ "kind": "reviewers", "logins": ["--help"], "on": true }),
        json!({ "kind": "reviewers", "logins": [], "on": true }),
    ] {
        assert_eq!(send(&world, write.clone()).await.status, 400, "{write}");
    }

    assert!(world.writes().is_empty());
}

#[tokio::test]
async fn reviewers_change_only_on_an_open_pull_request() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write(
        "view-12.json",
        &view_json(12, HEAD).replace("\"OPEN\"", "\"MERGED\""),
    );

    let reply = send(
        &world,
        json!({ "kind": "reviewers", "logins": ["ada"], "on": true }),
    )
    .await;

    assert_eq!(reply.status, 400);
    assert!(world.writes().is_empty());
}

#[tokio::test]
async fn a_label_write_announces_the_header_part() {
    let world = PrWorld::start().await;

    world.seed(12);
    send(
        &world,
        json!({ "kind": "labels", "add": ["docs"], "remove": [] }),
    )
    .await;

    let events = support::flow::journal(&world.world.binary.client).await;
    let announced = events.iter().any(|event| {
        matches!(&event.event, markhor_contract::event::Event::PrUpdated(each)
            if each.parts == vec![markhor_contract::pull_request_facts::PrPart::Header])
    });

    assert!(announced, "no pr.updated for the label write");
}
