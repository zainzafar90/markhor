use super::*;
use zenro_contract::ids::{ApprovalId, QuestionId};

fn row(chat: &str, at: &str, ask: PendingAsk) -> PendingRow {
    PendingRow {
        chat: chat.to_owned(),
        at: at.to_owned(),
        ask,
    }
}

fn approval(summary: &str) -> PendingAsk {
    PendingAsk::Approval {
        approval_id: ApprovalId::new_v7(),
        summary: summary.to_owned(),
    }
}

fn question(summary: &str) -> PendingAsk {
    PendingAsk::Question {
        question_id: QuestionId::new_v7(),
        summary: summary.to_owned(),
    }
}

#[test]
fn the_newest_pending_item_wins_across_kinds() {
    let found = newest_per_chat(vec![
        row("a", "2026-10-29T01:00:00Z", question("old question")),
        row("a", "2026-10-29T02:00:00Z", approval("newer approval")),
        row("b", "2026-10-29T03:00:00Z", question("only")),
    ]);

    assert!(
        matches!(&found["a"], PendingAsk::Approval { summary, .. } if summary == "newer approval")
    );
    assert!(matches!(&found["b"], PendingAsk::Question { .. }));
}

#[test]
fn a_tie_goes_to_the_question() {
    let at = "2026-10-29T01:00:00Z";

    for rows in [
        vec![row("a", at, approval("x")), row("a", at, question("y"))],
        vec![row("a", at, question("y")), row("a", at, approval("x"))],
    ] {
        assert!(matches!(
            newest_per_chat(rows)["a"],
            PendingAsk::Question { .. }
        ));
    }
}

#[test]
fn attention_follows_the_newest_item_only_when_something_is_asked() {
    let ask = approval("x");

    assert_eq!(
        attention_for(Some(AttentionKind::Question), Some(&ask)),
        Some(AttentionKind::Approval)
    );
    assert_eq!(
        attention_for(Some(AttentionKind::Recovery), Some(&ask)),
        Some(AttentionKind::Recovery)
    );
    assert_eq!(attention_for(None, Some(&ask)), None);
    assert_eq!(
        attention_for(Some(AttentionKind::Question), None),
        Some(AttentionKind::Question)
    );
}

#[test]
fn a_failed_run_keeps_a_redacted_capped_reason() {
    let outcome =
        outcome_of("failed", Some("x".repeat(500)), None).unwrap_or_else(|_| unreachable!());

    assert_eq!(outcome.reason.map(|text| text.chars().count()), Some(200));
}

#[test]
fn a_completed_run_has_no_reason_and_a_blank_error_uses_the_end_reason() {
    let done =
        outcome_of("completed", Some("noise".to_owned()), None).unwrap_or_else(|_| unreachable!());
    let limited = outcome_of(
        "failed",
        Some("  ".to_owned()),
        Some("rate_limit".to_owned()),
    )
    .unwrap_or_else(|_| unreachable!());

    assert_eq!(done.reason, None);
    assert_eq!(limited.reason.as_deref(), Some("rate_limit"));
}

#[test]
fn a_question_summary_is_its_first_question() {
    let raw = r#"[{"id":"q1","header":"h","question":"Which runner?","options":[],"multi_select":false,"allow_other":true}]"#;

    assert_eq!(question_summary(raw).unwrap_or_default(), "Which runner?");
    assert_eq!(question_summary("[]").unwrap_or_default(), NO_QUESTION_TEXT);
}
