use markhor_contract::pull_request_conversation::PrSide;

use super::*;

fn line(path: &str, line: u32, start: Option<u32>, body: &str) -> PrLineComment {
    PrLineComment {
        path: path.to_owned(),
        line,
        start_line: start,
        side: PrSide::Right,
        body: body.to_owned(),
    }
}

fn review(verdict: PrVerdict, summary: Option<&str>, comments: Vec<PrLineComment>) -> PrWrite {
    PrWrite::Review {
        verdict,
        summary: summary.map(str::to_owned),
        comments,
    }
}

#[test]
fn thread_ids_are_plain_ids_only() {
    assert!(thread_id_ok("PRRT_kwDOAAA1-x"));
    assert!(!thread_id_ok(""));
    assert!(!thread_id_ok("a b"));
    assert!(!thread_id_ok("x\"){a}"));
    assert!(!thread_id_ok(&"a".repeat(129)));
}

#[test]
fn a_blank_or_oversized_or_nul_comment_is_refused() {
    let blank = PrWrite::Comment {
        body: " \n".to_owned(),
    };
    let big = PrWrite::Comment {
        body: "x".repeat(TEXT_CAP + 1),
    };
    let nul = PrWrite::Comment {
        body: "a\0b".to_owned(),
    };
    let fine = PrWrite::Comment {
        body: "x".repeat(TEXT_CAP),
    };

    assert!(check_write(&blank).is_err());
    assert!(check_write(&big).is_err());
    assert!(check_write(&nul).is_err());
    assert!(check_write(&fine).is_ok());
}

#[test]
fn only_an_approval_may_be_empty() {
    assert!(check_write(&review(PrVerdict::Approve, None, vec![])).is_ok());
    assert!(check_write(&review(PrVerdict::Comment, Some(" "), vec![])).is_err());
    assert!(check_write(&review(PrVerdict::RequestChanges, None, vec![])).is_err());
    assert!(check_write(&review(PrVerdict::Comment, Some("x"), vec![])).is_ok());
    assert!(
        check_write(&review(
            PrVerdict::RequestChanges,
            None,
            vec![line("a", 1, None, "x")]
        ))
        .is_ok()
    );
}

#[test]
fn line_comments_need_a_path_a_real_line_and_an_ordered_range() {
    assert!(check_line_comment(&line("", 1, None, "x")).is_err());
    assert!(check_line_comment(&line("a\0", 1, None, "x")).is_err());
    assert!(check_line_comment(&line("a", 0, None, "x")).is_err());
    assert!(check_line_comment(&line("a", 3, Some(4), "x")).is_err());
    assert!(check_line_comment(&line("a", 3, Some(0), "x")).is_err());
    assert!(check_line_comment(&line("a", 3, Some(3), "x")).is_ok());
    assert!(check_line_comment(&line("a", 3, None, "")).is_err());
}

#[test]
fn a_review_holds_fifty_line_comments_and_no_more() {
    let many = |count: u32| (1..=count).map(|at| line("a", at, None, "x")).collect();

    assert!(check_write(&review(PrVerdict::Comment, None, many(50))).is_ok());
    assert!(check_write(&review(PrVerdict::Comment, None, many(51))).is_err());
}

#[test]
fn an_edit_needs_a_field_and_a_non_empty_title() {
    let edit = |title: Option<&str>, body: Option<&str>| PrWrite::Edit {
        title: title.map(str::to_owned),
        body: body.map(str::to_owned),
    };

    assert!(check_write(&edit(None, None)).is_err());
    assert!(check_write(&edit(Some("  "), None)).is_err());
    assert!(check_write(&edit(Some(&"t".repeat(257)), None)).is_err());
    assert!(check_write(&edit(None, Some(""))).is_ok());
    assert!(check_write(&edit(Some("Title"), None)).is_ok());
}

#[test]
fn a_comment_id_is_digits_only_and_a_comment_edit_needs_text() {
    use markhor_contract::pull_request_write::PrReaction;

    let react = |id: &str| PrWrite::React {
        comment_id: id.to_owned(),
        content: PrReaction::Eyes,
    };
    let edit = |id: &str, body: &str| PrWrite::EditComment {
        comment_id: id.to_owned(),
        body: body.to_owned(),
    };

    assert!(check_write(&react("5001")).is_ok());
    assert!(check_write(&react("")).is_err());
    assert!(check_write(&react("1/../x")).is_err());
    assert!(check_write(&react(&"1".repeat(21))).is_err());
    assert!(check_write(&edit("5001", "ok")).is_ok());
    assert!(check_write(&edit("5001", " ")).is_err());
}
