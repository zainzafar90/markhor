use markhor_contract::git_status::ChecksSummary;
use markhor_contract::pull_request_detail::PrCheckState::*;

use super::{parse_checks, summarize};
use crate::pull_request::state::{PENDING_CHECKS_TTL, checks_ttl};

const HEAD: &str = "3f9c2a71b0d84e5a96c1e7d2b4a8f0c35d6e1a92";

fn reply(nodes: &str, total: u32, extra: &str) -> String {
    format!(
        r#"{{"data":{{"repository":{{"pullRequest":{{"headRefOid":"{HEAD}",{extra}"commits":{{"nodes":[{{"commit":{{"statusCheckRollup":{{"contexts":{{"totalCount":{total},"nodes":[{nodes}]}}}}}}}}]}}}}}}}}}}"#
    )
}

fn run(name: &str, status: &str, conclusion: &str, required: &str) -> String {
    format!(
        r#"{{"__typename":"CheckRun","name":"{name}","status":"{status}","conclusion":{conclusion},"detailsUrl":"https://github.com/zain/site/actions/runs/9001/job/5","startedAt":"2026-10-26T09:00:00Z","completedAt":"2026-10-26T09:01:31Z","isRequired":{required}}}"#
    )
}

#[test]
fn a_failed_run_reads_failing_with_its_duration_and_rerun_flag() {
    let text = reply(&run("test", "COMPLETED", r#""FAILURE""#, "true"), 1, "");
    let read = parse_checks(&text).unwrap();
    let check = &read.checks.checks[0];

    assert_eq!(read.checks.head_sha, HEAD);
    assert_eq!(check.state, Failing);
    assert_eq!(check.duration_ms, Some(91_000));
    assert_eq!(check.required, Some(true));
    assert!(check.rerunnable);
    assert_eq!(read.checks.summary, ChecksSummary::Failing);
}

#[test]
fn failing_sort_first_then_pending_then_the_rest_keeping_order() {
    let nodes = [
        run("a-pass", "COMPLETED", r#""SUCCESS""#, "false"),
        run("b-pend", "IN_PROGRESS", "null", "false"),
        run("c-fail", "COMPLETED", r#""TIMED_OUT""#, "false"),
        run("d-skip", "COMPLETED", r#""SKIPPED""#, "false"),
    ]
    .join(",");
    let read = parse_checks(&reply(&nodes, 4, "")).unwrap();
    let names: Vec<&str> = read.checks.checks.iter().map(|c| c.name.as_str()).collect();

    assert_eq!(names, ["c-fail", "b-pend", "a-pass", "d-skip"]);
}

#[test]
fn a_status_context_maps_by_its_state_and_is_never_rerunnable() {
    let node = r#"{"__typename":"StatusContext","context":"ci/jenkins","state":"PENDING","targetUrl":"https://ci.example/1","isRequired":null}"#;
    let read = parse_checks(&reply(node, 1, "")).unwrap();
    let check = &read.checks.checks[0];

    assert_eq!(check.state, Pending);
    assert_eq!(check.required, None);
    assert!(!check.rerunnable);
    assert_eq!(check.duration_ms, None);
}

#[test]
fn a_cut_list_reports_shown_and_total() {
    let text = reply(&run("one", "COMPLETED", r#""SUCCESS""#, "false"), 412, "");
    let read = parse_checks(&text).unwrap();

    assert_eq!((read.checks.cut.shown, read.checks.cut.total), (1, 412));
}

#[test]
fn a_cut_list_of_passing_checks_never_claims_passing() {
    let text = reply(&run("one", "COMPLETED", r#""SUCCESS""#, "false"), 412, "");
    let read = parse_checks(&text).unwrap();

    assert_eq!(read.checks.summary, ChecksSummary::Pending);
}

#[test]
fn a_cut_list_with_a_failure_still_reads_failing() {
    let text = reply(&run("one", "COMPLETED", r#""FAILURE""#, "false"), 412, "");
    let read = parse_checks(&text).unwrap();

    assert_eq!(read.checks.summary, ChecksSummary::Failing);
}

#[test]
fn no_rollup_is_no_checks_not_an_error() {
    let text = format!(
        r#"{{"data":{{"repository":{{"pullRequest":{{"headRefOid":"{HEAD}","commits":{{"nodes":[{{"commit":{{"statusCheckRollup":null}}}}]}}}}}}}}}}"#
    );
    let read = parse_checks(&text).unwrap();

    assert!(read.checks.checks.is_empty());
    assert_eq!(read.checks.summary, ChecksSummary::NoChecks);
}

#[test]
fn viewer_facts_are_unknown_when_absent_and_known_when_null() {
    let absent = parse_checks(&reply("", 0, "")).unwrap();
    let known = parse_checks(&reply(
        "",
        0,
        r#""viewerDidAuthor":false,"viewerLatestReviewRequest":null,"#,
    ))
    .unwrap();
    let asked = parse_checks(&reply(
        "",
        0,
        r#""viewerDidAuthor":false,"viewerLatestReviewRequest":{"id":"RR1"},"#,
    ))
    .unwrap();

    assert_eq!(absent.viewer.authored, None);
    assert_eq!(absent.viewer.requested, None);
    assert_eq!(known.viewer.requested, Some(false));
    assert_eq!(known.viewer.authored, Some(false));
    assert_eq!(asked.viewer.requested, Some(true));
}

#[test]
fn a_non_https_details_link_is_dropped() {
    let node = run("x", "COMPLETED", r#""SUCCESS""#, "false").replace(
        "https://github.com/zain/site/actions/runs/9001/job/5",
        "javascript:alert(1)",
    );
    let read = parse_checks(&reply(&node, 1, "")).unwrap();

    assert_eq!(read.checks.checks[0].details_url, None);
    assert!(!read.checks.checks[0].rerunnable);
}

#[test]
fn a_bad_head_id_is_an_unreadable_reply_not_a_head() {
    let text = reply("", 0, "").replace(HEAD, "abc");

    assert!(parse_checks(&text).is_err());
}

#[test]
fn summary_matches_the_ship_bar_where_cancelled_counts_as_failing() {
    assert_eq!(summarize(&[Passing, Cancelled]), ChecksSummary::Failing);
    assert_eq!(summarize(&[Passing, Pending]), ChecksSummary::Pending);
    assert_eq!(summarize(&[Passing, Skipped]), ChecksSummary::Passing);
    assert_eq!(summarize(&[]), ChecksSummary::NoChecks);
}

#[test]
fn an_unrecognised_conclusion_reads_failing_rather_than_passing() {
    let text = reply(&run("x", "COMPLETED", r#""BRAND_NEW""#, "false"), 1, "");

    assert_eq!(parse_checks(&text).unwrap().checks.checks[0].state, Failing);
}

#[test]
fn a_failing_summary_with_a_pending_check_keeps_the_pending_ttl() {
    let nodes = format!(
        "{},{}",
        run("one", "COMPLETED", r#""FAILURE""#, "false"),
        run("two", "IN_PROGRESS", "null", "false")
    );
    let read = parse_checks(&reply(&nodes, 2, "")).unwrap();

    assert_eq!(read.checks.summary, ChecksSummary::Failing);
    assert_eq!(checks_ttl(&read), PENDING_CHECKS_TTL);
}
