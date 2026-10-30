#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::event::Event;
use markhor_contract::pull_request_facts::PrPart;
use serde_json::json;

use support::flow::journal;
use support::pull_requests::PrWorld;

#[tokio::test]
async fn two_devices_asking_at_once_share_one_gh_call_per_part() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("latency", "0.4");

    let (first, second) = tokio::join!(world.get("/12"), world.get("/12"));

    assert_eq!((first.status, second.status), (200, 200));
    assert_eq!(world.calls_of("pr view 12"), 2);
    assert_eq!(world.calls_of("pr diff 12"), 1);
    assert_eq!(world.calls_of("api graphql"), 2);
}

#[tokio::test]
async fn a_second_read_inside_the_ttl_makes_no_gh_call() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.get("/12").await;

    let before = world.gh().calls().lines().count();

    world.get("/12").await;
    world.get("/12/checks").await;

    assert_eq!(world.gh().calls().lines().count(), before);
}

#[tokio::test]
async fn settled_checks_polled_every_two_minutes_stay_within_the_ttl() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write(
        "graphql-checks.json",
        &support::pull_requests::checks_json(support::pull_requests::HEAD, "SUCCESS"),
    );
    world.get("/12/checks").await;
    world.get("/12/checks").await;
    world.get("/12/checks").await;

    assert_eq!(world.calls_of("api graphql"), 1);
}

#[tokio::test]
async fn refresh_reads_again_and_tells_other_devices_through_pr_updated() {
    let world = PrWorld::start().await;
    let client = &world.world.binary.client;

    world.seed(12);
    world.get("/12").await;

    assert_eq!(world.calls_of("pr view 12"), 2);

    let refreshed = world.get("/12?refresh=1").await;

    assert_eq!(refreshed.status, 200, "{}", refreshed.body);
    assert_eq!(world.calls_of("pr view 12"), 4);

    let events = journal(client).await;
    let updated: Vec<_> = events
        .iter()
        .filter_map(|event| match &event.event {
            Event::PrUpdated(each) => Some(each),
            _ => None,
        })
        .collect();

    assert_eq!(updated.len(), 1, "only the forced read announces");
    assert_eq!(updated[0].repo, "zain/site");
    assert_eq!(updated[0].number, 12);
    assert_eq!(
        serde_json::to_value(&updated[0].parts).unwrap(),
        json!(["header", "checks", "conversation", "files"])
    );
    assert!(updated[0].parts.contains(&PrPart::Files));
}

#[tokio::test]
async fn reading_a_pr_writes_nothing_durable_until_a_refresh() {
    let world = PrWorld::start().await;
    let client = &world.world.binary.client;

    world.seed(12);

    let before = journal(client).await.len();

    world.get("/12").await;
    world.get("/12/checks").await;
    world.get("").await;

    assert_eq!(journal(client).await.len(), before);
}
