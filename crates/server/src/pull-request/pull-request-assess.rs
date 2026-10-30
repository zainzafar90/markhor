use markhor_contract::git_status::ChecksSummary;
use markhor_contract::pull_request_facts::{Mergeable, PrGroup, PrReason, ReviewDecision};

/* None means unknown, never false */
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Viewer {
    pub authored: Option<bool>,
    pub requested: Option<bool>,
}

#[derive(Debug, Clone, Copy)]
pub struct Facts {
    pub open: bool,
    pub draft: bool,
    pub checks: Option<ChecksSummary>,
    pub review: Option<ReviewDecision>,
    pub mergeable: Mergeable,
    pub viewer: Viewer,
}

/* ready needs every input known */
pub fn reason(facts: &Facts) -> Option<PrReason> {
    if !facts.open {
        return None;
    }

    if facts.checks == Some(ChecksSummary::Failing) {
        return Some(PrReason::ChecksFailing);
    }

    if facts.review == Some(ReviewDecision::ChangesRequested) {
        return Some(PrReason::ChangesRequested);
    }

    if facts.mergeable == Mergeable::Conflicting {
        return Some(PrReason::ConflictsWithBase);
    }

    if facts.viewer.requested == Some(true) && !facts.draft {
        return Some(PrReason::ReviewRequested);
    }

    is_ready(facts).then_some(PrReason::ReadyToMerge)
}

fn is_ready(facts: &Facts) -> bool {
    let checks_good = matches!(
        facts.checks,
        Some(ChecksSummary::Passing | ChecksSummary::NoChecks)
    );
    let review_good = matches!(
        facts.review,
        Some(ReviewDecision::Approved | ReviewDecision::NotRequired)
    );

    !facts.draft && checks_good && review_good && facts.mergeable == Mergeable::Clean
}

pub fn group(facts: &Facts) -> PrGroup {
    if !facts.open {
        return PrGroup::Others;
    }

    let asked = facts.viewer.requested == Some(true) && !facts.draft;
    let mine = facts.viewer.authored == Some(true);
    let stuck = facts.checks == Some(ChecksSummary::Failing)
        || facts.review == Some(ReviewDecision::ChangesRequested);

    if asked || (mine && stuck) {
        return PrGroup::NeedsYou;
    }

    if mine {
        return PrGroup::Yours;
    }

    PrGroup::Others
}

#[cfg(test)]
#[path = "pull-request-assess-tests.rs"]
mod tests;
