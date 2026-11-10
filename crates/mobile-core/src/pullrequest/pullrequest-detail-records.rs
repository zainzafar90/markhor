use markhor_contract::pull_request_detail::PrDetail;
use markhor_contract::pull_request_facts::{PrSection, ReviewDecision};

use crate::pullrequest::pullrequest_records::{
    PullRequestChecks, PullRequestState, checks_of, state_of,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum PullRequestReview {
    Approved,
    ChangesRequested,
    ReviewRequired,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PullRequestDetail {
    pub number: u64,
    pub url: String,
    pub title: String,
    pub author: String,
    pub state: PullRequestState,
    pub head_branch: String,
    pub base_branch: String,
    pub head_sha: String,
    /* none: unknown, unreadable, or nothing ran */
    pub checks: Option<PullRequestChecks>,
    pub review: Option<PullRequestReview>,
    pub reviewers: Vec<String>,
}

fn review_of(review: Option<ReviewDecision>) -> Option<PullRequestReview> {
    match review? {
        ReviewDecision::Approved => Some(PullRequestReview::Approved),
        ReviewDecision::ChangesRequested => Some(PullRequestReview::ChangesRequested),
        ReviewDecision::ReviewRequired => Some(PullRequestReview::ReviewRequired),
        ReviewDecision::NotRequired => None,
    }
}

impl From<PrDetail> for PullRequestDetail {
    fn from(detail: PrDetail) -> Self {
        let header = detail.header;
        let checks = match detail.checks {
            PrSection::Ready(checks) => checks_of(Some(checks.summary)),
            PrSection::Failed(_) => None,
        };

        Self {
            number: header.number,
            url: header.url,
            title: header.title,
            author: header.author,
            state: state_of(header.state),
            head_branch: header.head_branch,
            base_branch: header.base_branch,
            head_sha: header.head_sha,
            checks,
            review: review_of(header.review),
            reviewers: header.reviewers,
        }
    }
}

#[cfg(test)]
#[path = "pullrequest-detail-records-tests.rs"]
mod tests;
