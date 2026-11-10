use markhor_contract::git_status::PrState;
use markhor_contract::pull_request_facts::{Mergeable, ReviewDecision};

use super::{parse_header, repo_of_url};

const HEAD: &str = "3f9c2a71b0d84e5a96c1e7d2b4a8f0c35d6e1a92";

fn view(overrides: &[(&str, &str)]) -> String {
    let mut fields = vec![
        ("number", "12".to_owned()),
        (
            "url",
            r#""https://github.com/zain/site/pull/12""#.to_owned(),
        ),
        ("title", r#""Add the share sheet""#.to_owned()),
        ("body", r#""Adds it.""#.to_owned()),
        ("author", r#"{"login":"zain","is_bot":false}"#.to_owned()),
        ("state", r#""OPEN""#.to_owned()),
        ("isDraft", "false".to_owned()),
        ("headRefName", r#""feature""#.to_owned()),
        ("baseRefName", r#""main""#.to_owned()),
        ("headRefOid", format!("\"{HEAD}\"")),
        ("reviewDecision", r#""APPROVED""#.to_owned()),
        ("mergeable", r#""MERGEABLE""#.to_owned()),
        ("autoMergeRequest", "null".to_owned()),
        ("additions", "120".to_owned()),
        ("deletions", "14".to_owned()),
        ("changedFiles", "3".to_owned()),
        ("updatedAt", r#""2026-10-26T08:45:00Z""#.to_owned()),
    ];

    for (key, value) in overrides {
        fields.retain(|(name, _)| name != key);
        fields.push((key, (*value).to_owned()));
    }

    let body: Vec<String> = fields.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();

    format!("{{{}}}", body.join(","))
}

#[test]
fn a_full_view_reads_into_the_header_with_the_repo_from_its_url() {
    let header = parse_header(&view(&[]), 12).unwrap();

    assert_eq!(header.repo, "zain/site");
    assert_eq!(header.state, PrState::Open);
    assert_eq!(header.review, Some(ReviewDecision::Approved));
    assert_eq!(header.mergeable, Mergeable::Clean);
    assert_eq!(
        (header.additions, header.changed_files),
        (Some(120), Some(3))
    );
    assert!(!header.auto_merge);
    assert_eq!(header.reason, None);
}

#[test]
fn an_auto_merge_request_reads_as_on() {
    let on = r#"{"enabledAt":"2026-10-26T08:00:00Z"}"#;
    let header = parse_header(&view(&[("autoMergeRequest", on)]), 12).unwrap();

    assert!(header.auto_merge);
}

#[test]
fn an_open_draft_reads_as_draft_and_merged_stays_merged() {
    let draft = parse_header(&view(&[("isDraft", "true")]), 12).unwrap();
    let merged = parse_header(&view(&[("state", r#""MERGED""#), ("isDraft", "true")]), 12).unwrap();

    assert_eq!(draft.state, PrState::Draft);
    assert_eq!(merged.state, PrState::Merged);
}

#[test]
fn an_empty_review_decision_is_not_required_and_a_missing_one_is_unknown() {
    let empty = parse_header(&view(&[("reviewDecision", r#""""#)]), 12).unwrap();
    let null = parse_header(&view(&[("reviewDecision", "null")]), 12).unwrap();

    assert_eq!(empty.review, Some(ReviewDecision::NotRequired));
    assert_eq!(null.review, None);
}

#[test]
fn mergeable_unknown_stays_unknown_not_clean() {
    let unknown = parse_header(&view(&[("mergeable", r#""UNKNOWN""#)]), 12).unwrap();
    let conflict = parse_header(&view(&[("mergeable", r#""CONFLICTING""#)]), 12).unwrap();

    assert_eq!(unknown.mergeable, Mergeable::Unknown);
    assert_eq!(conflict.mergeable, Mergeable::Conflicting);
}

#[test]
fn a_reply_for_another_number_is_refused() {
    assert!(parse_header(&view(&[]), 13).is_err());
}

#[test]
fn a_head_that_is_not_a_full_commit_id_is_refused() {
    assert!(parse_header(&view(&[("headRefOid", r#""abc""#)]), 12).is_err());
}

#[test]
fn a_long_body_is_redacted_then_cut_and_says_so() {
    let body = format!("\"ghp_abcdefghijkl1234 {}\"", "x".repeat(70 * 1024));
    let header = parse_header(&view(&[("body", &body)]), 12).unwrap();

    assert!(header.body_cut);
    assert!(header.body.starts_with("*** x"));
    assert_eq!(header.body.len(), 64 * 1024);
}

#[test]
fn a_missing_body_is_empty_and_a_deleted_author_is_ghost() {
    let header = parse_header(&view(&[("body", "null"), ("author", "null")]), 12).unwrap();

    assert_eq!(header.body, "");
    assert_eq!(header.author, "ghost");
}

#[test]
fn only_the_exact_github_host_names_a_repo() {
    assert_eq!(
        repo_of_url("https://github.com/zain/site/pull/1").as_deref(),
        Some("zain/site")
    );
    assert_eq!(
        repo_of_url("https://github.com.evil.io/zain/site/pull/1"),
        None
    );
    assert_eq!(repo_of_url("https://example.com/github.com/a/b"), None);
    assert_eq!(repo_of_url("https://github.com/zain"), None);
    assert_eq!(
        repo_of_url("https://acme.ghe.com/zain/site/pull/1").as_deref(),
        Some("zain/site")
    );
    assert_eq!(repo_of_url("https://evil.com#.ghe.com/zain/site"), None);
}

#[test]
fn requested_teams_read_with_the_org_and_users_stay_reviewers() {
    let requests = r#"[
        {"__typename":"User","login":"ada"},
        {"__typename":"Team","name":"Core crew","slug":"core"}
    ]"#;
    let header = parse_header(&view(&[("reviewRequests", requests)]), 12).unwrap();

    assert_eq!(header.reviewers, vec!["ada"]);
    assert_eq!(header.review_teams.len(), 1);
    assert_eq!(header.review_teams[0].slug, "zain/core");
    assert_eq!(header.review_teams[0].name, "Core crew");
}

#[test]
fn a_view_without_requests_has_no_teams() {
    assert!(
        parse_header(&view(&[]), 12)
            .unwrap()
            .review_teams
            .is_empty()
    );
}
