#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::pull_request_facts::{PrGroup, PrReason};
use markhor_contract::pull_request_list::PrList;
use serde_json::{Value, json};

use support::pull_requests::{PrWorld, list_json};

fn row(number: u64, author: &str, extra: Value) -> Value {
    let mut base: Value = serde_json::from_str::<Vec<Value>>(&list_json(&[number]))
        .unwrap()
        .remove(0);

    base["author"] = json!({ "login": author });

    for (key, value) in extra.as_object().into_iter().flatten() {
        base[key] = value.clone();
    }

    base
}

#[tokio::test]
async fn the_list_groups_needs_you_yours_and_others_with_plain_reasons() {
    let world = PrWorld::start().await;
    let rows = json!([
        row(1, "other", json!({})),
        row(
            2,
            "zain",
            json!({ "statusCheckRollup": [{"status":"COMPLETED","conclusion":"SUCCESS"}] })
        ),
        row(
            3,
            "other",
            json!({ "reviewRequests": [{ "login": "zain" }] })
        ),
        row(4, "zain", json!({})),
    ]);

    world.write("pr-list.json", &rows.to_string());

    let reply = world.get("").await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let list: PrList = reply.json();
    let order: Vec<(u64, PrGroup)> = list.rows.iter().map(|r| (r.number, r.group)).collect();

    assert_eq!(list.repo, "zain/site");
    assert_eq!(
        order,
        [
            (3, PrGroup::NeedsYou),
            (4, PrGroup::NeedsYou),
            (2, PrGroup::Yours),
            (1, PrGroup::Others)
        ]
    );
    assert_eq!(list.rows[1].reason, Some(PrReason::ChecksFailing));
}

#[tokio::test]
async fn the_list_pages_at_fifty_and_load_more_continues_from_the_cursor() {
    let world = PrWorld::start().await;
    let numbers: Vec<u64> = (1..=120).collect();

    world.write("pr-list.json", &list_json(&numbers));

    let first: PrList = world.get("").await.json();
    let second: PrList = world.get("?cursor=50").await.json();
    let last: PrList = world.get("?cursor=100").await.json();

    assert_eq!(
        (first.rows.len(), first.next_cursor.as_deref()),
        (50, Some("50"))
    );
    assert_eq!(
        (second.rows.len(), second.next_cursor.as_deref()),
        (50, Some("100"))
    );
    assert_eq!((last.rows.len(), last.next_cursor), (20, None));
    assert_eq!(first.rows.iter().filter(|r| r.number <= 50).count(), 50);
    assert_eq!(second.rows.iter().filter(|r| r.number > 50).count(), 50);
}

#[tokio::test]
async fn an_empty_list_still_names_the_repo() {
    let world = PrWorld::start().await;

    world.write("pr-list.json", "[]");

    let list: PrList = world.get("").await.json();

    assert!(list.rows.is_empty());
    assert_eq!(list.repo, "zain/site");
}

#[tokio::test]
async fn a_list_read_inside_the_ttl_makes_no_second_gh_call_and_is_one_call_per_part() {
    let world = PrWorld::start().await;

    world.write("pr-list.json", &list_json(&[1]));
    world.get("").await;
    world.get("").await;

    assert_eq!(world.calls_of("pr list"), 1);
    assert_eq!(world.calls_of("api user"), 1);
}

#[tokio::test]
async fn a_logged_out_list_fails_whole_with_the_class_and_a_bad_cursor_is_invalid() {
    let world = PrWorld::start().await;

    world.write("pr-list.json", "[]");
    world.write("fail-list", "please run:  gh auth login");

    assert_eq!(world.get("").await.status, 422);
    assert_eq!(world.get("?cursor=abc").await.status, 400);
}

#[tokio::test]
async fn an_unknown_project_is_not_found() {
    let world = PrWorld::start().await;
    let path = format!("/v1/projects/{}/prs", uuid::Uuid::now_v7());
    let reply = world.world.binary.client.get(&path).await;

    assert_eq!(reply.status, 404, "{}", reply.body);
}

#[tokio::test]
async fn later_pages_inside_the_ttl_come_from_the_held_list() {
    let world = PrWorld::start().await;
    let numbers: Vec<u64> = (1..=120).collect();

    world.write("pr-list.json", &list_json(&numbers));
    world.get("").await;
    world.get("?cursor=50").await;

    assert_eq!(world.calls_of("pr list"), 1);

    world.get("?cursor=100").await;

    assert_eq!(world.calls_of("pr list"), 2);
}

#[tokio::test]
async fn filters_ride_one_list_call_and_each_filter_has_its_own_held_page() {
    let world = PrWorld::start().await;

    world.write("pr-list.json", &list_json(&[1]));
    world.get("").await;
    world
        .get("?state=merged&mine=1&review_requested=1&draft=1&label=bug")
        .await;
    world
        .get("?state=merged&mine=1&review_requested=1&draft=1&label=bug")
        .await;

    let calls = world.gh().calls();

    assert_eq!(world.calls_of("pr list"), 2);
    assert!(
        calls.contains(
            "--state=merged --author=@me --search=review-requested:@me --draft --label=bug"
        )
    );
    assert_eq!(world.calls_of("api user"), 1);
}

#[tokio::test]
async fn a_bad_filter_is_invalid_before_any_gh_call() {
    let world = PrWorld::start().await;

    world.write("pr-list.json", "[]");

    assert_eq!(world.get("?state=all").await.status, 400);
    assert_eq!(world.get("?label=a%2Cb").await.status, 400);
    assert_eq!(world.calls_of("pr list"), 0);
}

#[tokio::test]
async fn a_row_carries_its_state_and_labels() {
    let world = PrWorld::start().await;
    let rows = json!([row(
        1,
        "zain",
        json!({ "state": "MERGED", "labels": [{ "name": "bug" }] })
    )]);

    world.write("pr-list.json", &rows.to_string());

    let list: PrList = world.get("?state=merged").await.json();

    assert_eq!(
        list.rows[0].state,
        markhor_contract::git_status::PrState::Merged
    );
    assert_eq!(list.rows[0].labels, ["bug"]);
    assert_eq!(list.rows[0].group, PrGroup::Others);
}
