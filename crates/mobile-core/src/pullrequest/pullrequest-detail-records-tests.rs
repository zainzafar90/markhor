use markhor_contract::git_status::{ChecksSummary, PrState};
use markhor_contract::ids::EnvironmentId;
use markhor_contract::pull_request_detail::{PrChecks, PrHeader};
use markhor_contract::pull_request_facts::{
    Mergeable, PrCut, PrFailure, PrFailureClass, PrSection,
};

use super::*;

fn header(review: Option<ReviewDecision>) -> PrHeader {
    PrHeader {
        repo: "a/b".to_owned(),
        number: 7,
        url: "https://github.com/a/b/pull/7".to_owned(),
        title: "Fix it".to_owned(),
        body: String::new(),
        body_cut: false,
        author: "zain".to_owned(),
        state: PrState::Open,
        head_branch: "fix".to_owned(),
        base_branch: "main".to_owned(),
        head_sha: "0".repeat(40),
        review,
        mergeable: Mergeable::Clean,
        auto_merge: false,
        labels: Vec::new(),
        reviewers: vec!["sam".to_owned()],
        review_teams: Vec::new(),
        additions: None,
        deletions: None,
        changed_files: None,
        updated_at: "2026-11-10T00:00:00Z".to_owned(),
        reason: None,
    }
}

fn detail(review: Option<ReviewDecision>, checks: PrSection<PrChecks>) -> PrDetail {
    let cut = PrCut { shown: 0, total: 0 };

    PrDetail {
        environment_id: EnvironmentId::new_v7(),
        header: header(review),
        checks,
        conversation: PrSection::Failed(PrFailure {
            class: PrFailureClass::GhTimeout,
            reset_at: None,
        }),
        files: PrSection::Ready(markhor_contract::pull_request_detail::PrFiles {
            head_sha: "0".repeat(40),
            files: Vec::new(),
            cut,
        }),
    }
}

fn ready(summary: ChecksSummary) -> PrSection<PrChecks> {
    PrSection::Ready(PrChecks {
        head_sha: "0".repeat(40),
        summary,
        checks: Vec::new(),
        cut: PrCut { shown: 0, total: 0 },
    })
}

#[test]
fn the_header_and_checks_summary_carry_over() {
    let mapped = PullRequestDetail::from(detail(
        Some(ReviewDecision::Approved),
        ready(ChecksSummary::Failing),
    ));

    assert_eq!(mapped.head_branch, "fix");
    assert_eq!(mapped.reviewers, vec!["sam".to_owned()]);
    assert_eq!(mapped.review, Some(PullRequestReview::Approved));
    assert_eq!(mapped.checks, Some(PullRequestChecks::Failing));
}

#[test]
fn a_failed_checks_section_shows_no_checks_not_a_guess() {
    let failed = PrSection::Failed(PrFailure {
        class: PrFailureClass::GhTimeout,
        reset_at: None,
    });
    let mapped = PullRequestDetail::from(detail(None, failed));

    assert_eq!(mapped.checks, None);
    assert_eq!(mapped.review, None);
}

#[test]
fn not_required_review_shows_nothing() {
    let mapped = PullRequestDetail::from(detail(
        Some(ReviewDecision::NotRequired),
        ready(ChecksSummary::NoChecks),
    ));

    assert_eq!(mapped.review, None);
}
