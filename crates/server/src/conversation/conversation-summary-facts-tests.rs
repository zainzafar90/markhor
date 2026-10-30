use super::*;
use markhor_contract::ids::{ApprovalId, QuestionId};

fn row(chat: &str, ordinal: i64, ask: PendingAsk) -> PendingRow {
    PendingRow {
        chat: chat.to_owned(),
        ordinal,
        ask,
    }
}

fn approval() -> PendingAsk {
    PendingAsk::Approval {
        approval_id: ApprovalId::new_v7(),
        summary: "Run a command".to_owned(),
    }
}

fn question() -> PendingAsk {
    PendingAsk::Question {
        question_id: QuestionId::new_v7(),
        summary: QUESTION_LABEL.to_owned(),
    }
}

#[test]
fn the_highest_ordinal_wins_across_and_within_kinds() {
    let found = newest_per_chat(vec![
        row("a", 3, question()),
        row("a", 7, approval()),
        row("a", 5, question()),
        row("b", 2, approval()),
        row("b", 9, approval()),
    ]);

    assert!(matches!(found["a"], PendingAsk::Approval { .. }));
    assert!(matches!(found["b"], PendingAsk::Approval { .. }));
    assert_eq!(found.len(), 2);
}

#[test]
fn input_order_does_not_change_the_winner() {
    let rows = || vec![row("a", 7, question()), row("a", 3, approval())];
    let mut reversed = rows();

    reversed.reverse();
    assert!(matches!(
        newest_per_chat(rows())["a"],
        PendingAsk::Question { .. }
    ));
    assert!(matches!(
        newest_per_chat(reversed)["a"],
        PendingAsk::Question { .. }
    ));
}

#[test]
fn attention_follows_the_newest_item_only_when_something_is_asked() {
    let ask = approval();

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
fn outcomes_carry_labels_never_error_text() {
    let failed = outcome_of("failed", Some("password=hunter2 boom"), None)
        .unwrap_or_else(|_| unreachable!());
    let done = outcome_of("completed", Some("noise"), None).unwrap_or_else(|_| unreachable!());
    let limited =
        outcome_of("failed", Some("x"), Some("rate_limit")).unwrap_or_else(|_| unreachable!());

    assert_eq!(failed.reason.as_deref(), Some("Agent error"));
    assert_eq!(done.reason, None);
    assert_eq!(limited.reason.as_deref(), Some("Rate limited"));
}
