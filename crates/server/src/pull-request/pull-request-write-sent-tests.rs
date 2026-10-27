use zenro_contract::pull_request_draft::{PrDraftBody, PrDraftKind};
use zenro_contract::pull_request_write::{PrVerdict, PrWrite};

use super::draft_was_sent;

fn draft(kind: PrDraftKind, text: &str) -> PrDraftBody {
    PrDraftBody {
        kind,
        thread_id: None,
        text: text.to_owned(),
        verdict: None,
        head: None,
        line_comments: Vec::new(),
    }
}

#[test]
fn a_comment_draft_matches_the_trimmed_body_that_was_sent() {
    let write = PrWrite::Comment {
        body: "hello".to_owned(),
    };

    assert!(draft_was_sent(
        &draft(PrDraftKind::Comment, " hello \n"),
        &write
    ));
    assert!(!draft_was_sent(
        &draft(PrDraftKind::Comment, "hello there"),
        &write
    ));
}

#[test]
fn a_review_draft_needs_the_same_verdict_summary_and_line_comments() {
    let write = PrWrite::Review {
        verdict: PrVerdict::Approve,
        summary: None,
        comments: Vec::new(),
    };
    let mut approved = draft(PrDraftKind::Review, "  ");

    approved.verdict = Some(PrVerdict::Approve);

    assert!(draft_was_sent(&approved, &write));

    approved.verdict = None;

    assert!(!draft_was_sent(&approved, &write));
}

#[test]
fn a_write_with_no_draft_never_matches() {
    let write = PrWrite::Ready { ready: true };

    assert!(!draft_was_sent(&draft(PrDraftKind::Comment, ""), &write));
}
