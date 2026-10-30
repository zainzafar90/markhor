use markhor_contract::pull_request_conversation::PrSide;
use markhor_contract::pull_request_write::{PrLineComment, PrVerdict};

use super::*;

fn draft(kind: PrDraftKind, thread: Option<&str>) -> PrDraftBody {
    PrDraftBody {
        kind,
        thread_id: thread.map(str::to_owned),
        text: "text".to_owned(),
        verdict: None,
        head: None,
        line_comments: vec![],
    }
}

fn line_comment() -> PrLineComment {
    PrLineComment {
        path: "a.ts".to_owned(),
        line: 3,
        start_line: None,
        side: PrSide::Right,
        body: "x".to_owned(),
    }
}

#[test]
fn only_a_reply_draft_has_a_thread() {
    assert!(check_draft(&draft(PrDraftKind::Reply, Some("PRRT_1"))).is_ok());
    assert!(check_draft(&draft(PrDraftKind::Reply, None)).is_err());
    assert!(check_draft(&draft(PrDraftKind::Reply, Some("bad id"))).is_err());
    assert!(check_draft(&draft(PrDraftKind::Comment, Some("PRRT_1"))).is_err());
    assert!(check_draft(&draft(PrDraftKind::Comment, None)).is_ok());
}

#[test]
fn only_a_review_draft_has_a_verdict_head_and_line_comments() {
    let mut comment = draft(PrDraftKind::Comment, None);

    comment.verdict = Some(PrVerdict::Approve);
    assert!(check_draft(&comment).is_err());

    let mut comment = draft(PrDraftKind::Comment, None);

    comment.line_comments = vec![line_comment()];
    assert!(check_draft(&comment).is_err());

    let mut review = draft(PrDraftKind::Review, None);

    review.verdict = Some(PrVerdict::Comment);
    review.head = Some("a".repeat(40));
    review.line_comments = vec![line_comment()];
    assert!(check_draft(&review).is_ok());

    review.head = Some("short".to_owned());
    assert!(check_draft(&review).is_err());
}

#[test]
fn a_draft_over_the_text_cap_is_refused() {
    let mut big = draft(PrDraftKind::Comment, None);

    big.text = "x".repeat(TEXT_CAP + 1);
    assert!(check_draft(&big).is_err());
}

#[test]
fn the_thread_key_is_empty_unless_the_draft_is_a_reply() {
    assert_eq!(thread_key(PrDraftKind::Review, None).unwrap(), "");
    assert_eq!(thread_key(PrDraftKind::Reply, Some("T_1")).unwrap(), "T_1");
}
