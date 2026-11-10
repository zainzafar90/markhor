use markhor_contract::git_status::ChecksSummary;
use markhor_contract::pull_request_facts::{PrGroup, PrReason};
use serde_json::{Value, json};

use super::{fetch_limit, page_of, repo_of_rows};
use crate::pull_request::state::HeldRows;

fn pr(number: u64, author: &str, updated: &str, extra: Value) -> Value {
    let mut base = json!({
        "number": number,
        "url": format!("https://github.com/zain/site/pull/{number}"),
        "title": format!("PR {number}"),
        "author": { "login": author },
        "headRefName": "feature",
        "baseRefName": "main",
        "isDraft": false,
        "state": "OPEN",
        "labels": [],
        "statusCheckRollup": [{ "status": "COMPLETED", "conclusion": "SUCCESS" }],
        "reviewDecision": "",
        "reviewRequests": [],
        "mergeable": "MERGEABLE",
        "additions": 3,
        "deletions": 1,
        "updatedAt": updated,
    });

    for (key, value) in extra.as_object().into_iter().flatten() {
        base[key] = value.clone();
    }

    base
}

#[test]
fn rows_group_needs_you_then_yours_then_others_each_newest_first() {
    let listed = vec![
        pr(1, "other", "2026-10-26T01:00:00Z", json!({})),
        pr(2, "zain", "2026-10-26T02:00:00Z", json!({})),
        pr(
            3,
            "other",
            "2026-10-26T03:00:00Z",
            json!({ "reviewRequests": [{ "login": "zain" }] }),
        ),
        pr(4, "other", "2026-10-26T04:00:00Z", json!({})),
    ];
    let (rows, _) = page_of(&listed, 0, "zain").unwrap();
    let order: Vec<(u64, PrGroup)> = rows.iter().map(|row| (row.number, row.group)).collect();

    assert_eq!(
        order,
        [
            (3, PrGroup::NeedsYou),
            (2, PrGroup::Yours),
            (4, PrGroup::Others),
            (1, PrGroup::Others)
        ]
    );
}

#[test]
fn my_pr_with_failing_checks_needs_me_and_says_why() {
    let failing =
        json!({ "statusCheckRollup": [{ "status": "COMPLETED", "conclusion": "FAILURE" }] });
    let (rows, _) = page_of(&[pr(5, "zain", "2026-10-26T01:00:00Z", failing)], 0, "zain").unwrap();

    assert_eq!(rows[0].group, PrGroup::NeedsYou);
    assert_eq!(rows[0].reason, Some(PrReason::ChecksFailing));
    assert_eq!(rows[0].checks, Some(ChecksSummary::Failing));
}

#[test]
fn someone_elses_pr_carries_no_reason() {
    let failing =
        json!({ "statusCheckRollup": [{ "status": "COMPLETED", "conclusion": "FAILURE" }] });
    let (rows, _) = page_of(
        &[pr(6, "other", "2026-10-26T01:00:00Z", failing)],
        0,
        "zain",
    )
    .unwrap();

    assert_eq!(rows[0].group, PrGroup::Others);
    assert_eq!(rows[0].reason, None);
}

#[test]
fn a_page_is_fifty_rows_and_the_cursor_names_the_next_offset() {
    let listed: Vec<Value> = (1..=120)
        .map(|number| pr(number, "other", "2026-10-26T01:00:00Z", json!({})))
        .collect();
    let (first, next) = page_of(&listed, 0, "zain").unwrap();
    let (second, after) = page_of(&listed, 50, "zain").unwrap();
    let (last, end) = page_of(&listed, 100, "zain").unwrap();

    assert_eq!((first.len(), next.as_deref()), (50, Some("50")));
    assert_eq!((second.len(), after.as_deref()), (50, Some("100")));
    assert_eq!((last.len(), end), (20, None));
}

#[test]
fn the_fetch_asks_for_one_row_past_the_page_to_know_if_more_follow() {
    assert_eq!(fetch_limit(0), 51);
    assert_eq!(fetch_limit(50), 101);
}

#[test]
fn a_missing_rollup_is_unknown_checks_not_no_checks() {
    let mut value = pr(7, "other", "2026-10-26T01:00:00Z", json!({}));

    value.as_object_mut().unwrap().remove("statusCheckRollup");

    let (rows, _) = page_of(&[value], 0, "zain").unwrap();

    assert_eq!(rows[0].checks, None);
}

#[test]
fn a_team_request_never_matches_the_viewer() {
    let team = json!({ "reviewRequests": [{ "name": "core", "slug": "core" }] });
    let (rows, _) = page_of(&[pr(8, "other", "2026-10-26T01:00:00Z", team)], 0, "zain").unwrap();

    assert_eq!(rows[0].group, PrGroup::Others);
}

#[test]
fn a_row_gh_printed_wrongly_fails_the_list_instead_of_being_skipped() {
    let broken = json!({ "number": "x" });

    assert!(page_of(&[broken], 0, "zain").is_err());
}

#[test]
fn the_repo_comes_from_the_first_rows_url() {
    let listed = vec![pr(1, "a", "2026-10-26T01:00:00Z", json!({}))];

    assert_eq!(repo_of_rows(&listed).as_deref(), Some("zain/site"));
    assert_eq!(repo_of_rows(&[]), None);
}

#[test]
fn held_rows_cover_a_page_only_when_they_reach_past_its_cursor() {
    let held = |count: usize, complete: bool| HeldRows {
        rows: vec![json!({}); count],
        complete,
    };

    assert!(held(51, false).covers(0));
    assert!(!held(51, false).covers(50));
    assert!(held(101, false).covers(50));
    assert!(held(3, true).covers(100));
}
