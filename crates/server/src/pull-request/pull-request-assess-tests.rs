use markhor_contract::git_status::ChecksSummary;
use markhor_contract::pull_request_facts::{Mergeable, PrGroup, PrReason, ReviewDecision};

use super::{Facts, Viewer, group, reason};

fn ready() -> Facts {
    Facts {
        open: true,
        draft: false,
        checks: Some(ChecksSummary::Passing),
        review: Some(ReviewDecision::Approved),
        mergeable: Mergeable::Clean,
        viewer: Viewer {
            authored: Some(false),
            requested: Some(false),
        },
    }
}

#[test]
fn all_good_and_known_is_ready_to_merge() {
    assert_eq!(reason(&ready()), Some(PrReason::ReadyToMerge));
}

#[test]
fn no_review_required_and_no_checks_configured_still_read_as_ready() {
    let facts = Facts {
        review: Some(ReviewDecision::NotRequired),
        checks: Some(ChecksSummary::NoChecks),
        ..ready()
    };

    assert_eq!(reason(&facts), Some(PrReason::ReadyToMerge));
}

#[test]
fn any_unknown_input_is_never_ready() {
    let unknown = [
        Facts {
            checks: None,
            ..ready()
        },
        Facts {
            review: None,
            ..ready()
        },
        Facts {
            mergeable: Mergeable::Unknown,
            ..ready()
        },
        Facts {
            checks: Some(ChecksSummary::Pending),
            ..ready()
        },
        Facts {
            draft: true,
            ..ready()
        },
    ];

    for facts in unknown {
        assert_eq!(reason(&facts), None, "{facts:?}");
    }
}

#[test]
fn failing_checks_win_over_changes_requested_then_conflicts() {
    let facts = Facts {
        checks: Some(ChecksSummary::Failing),
        review: Some(ReviewDecision::ChangesRequested),
        mergeable: Mergeable::Conflicting,
        ..ready()
    };

    assert_eq!(reason(&facts), Some(PrReason::ChecksFailing));
    assert_eq!(
        reason(&Facts {
            checks: Some(ChecksSummary::Passing),
            ..facts
        }),
        Some(PrReason::ChangesRequested)
    );
    assert_eq!(
        reason(&Facts {
            review: Some(ReviewDecision::Approved),
            checks: Some(ChecksSummary::Passing),
            ..facts
        }),
        Some(PrReason::ConflictsWithBase)
    );
}

#[test]
fn a_review_request_on_a_ready_looking_pr_reads_as_review_requested() {
    let facts = Facts {
        viewer: Viewer {
            authored: Some(false),
            requested: Some(true),
        },
        ..ready()
    };

    assert_eq!(reason(&facts), Some(PrReason::ReviewRequested));
}

#[test]
fn a_closed_pr_has_no_reason() {
    assert_eq!(
        reason(&Facts {
            open: false,
            ..ready()
        }),
        None
    );
}

#[test]
fn review_requested_of_me_needs_me_unless_it_is_a_draft() {
    let asked = Viewer {
        authored: Some(false),
        requested: Some(true),
    };

    assert_eq!(
        group(&Facts {
            viewer: asked,
            ..ready()
        }),
        PrGroup::NeedsYou
    );
    assert_eq!(
        group(&Facts {
            viewer: asked,
            draft: true,
            ..ready()
        }),
        PrGroup::Others
    );
}

#[test]
fn mine_needs_me_only_with_failing_checks_or_changes_requested() {
    let mine = Viewer {
        authored: Some(true),
        requested: Some(false),
    };

    assert_eq!(
        group(&Facts {
            viewer: mine,
            ..ready()
        }),
        PrGroup::Yours
    );
    assert_eq!(
        group(&Facts {
            viewer: mine,
            checks: Some(ChecksSummary::Failing),
            ..ready()
        }),
        PrGroup::NeedsYou
    );
    assert_eq!(
        group(&Facts {
            viewer: mine,
            review: Some(ReviewDecision::ChangesRequested),
            ..ready()
        }),
        PrGroup::NeedsYou
    );
}

#[test]
fn unknown_viewer_facts_never_put_a_pr_in_needs_you() {
    let unknown = Viewer {
        authored: None,
        requested: None,
    };
    let facts = Facts {
        viewer: unknown,
        checks: Some(ChecksSummary::Failing),
        ..ready()
    };

    assert_eq!(group(&facts), PrGroup::Others);
}
