use std::slice::from_ref;

use zenro_contract::block::ConversationStatus;
use zenro_contract::conversation_outcome::LastRunOutcome;
use zenro_contract::event::RunEndStatus;

use super::*;
use crate::inbox::inbox_kit::{MINUTE, NOW, chat, snoozed_until, unread, waiting};

#[test]
fn away_starts_at_thirty_minutes() {
    assert!(!was_away(NOW, NOW + 30 * MINUTE - 1));
    assert!(was_away(NOW, NOW + 30 * MINUTE));
    assert!(!was_away(NOW, NOW - 1));
}

#[test]
fn catch_up_orders_reasons_then_newest_first() {
    let mut failed = unread(5);
    failed.last_run_outcome = Some(LastRunOutcome {
        status: RunEndStatus::Failed,
        reason: None,
    });
    let mut working = chat(3);
    working.status = ConversationStatus::Running;
    let rows = [unread(9), working, failed, unread(2), waiting(4), chat(1)];
    let entries = changed_chats(&rows, &rows, NOW - 30 * MINUTE, NOW);

    assert_eq!(
        entries.iter().map(|entry| entry.reason).collect::<Vec<_>>(),
        [
            AwayReason::Asked,
            AwayReason::Failed,
            AwayReason::Finished,
            AwayReason::Finished,
            AwayReason::Reported,
        ]
    );
    assert_eq!(entries[2].id, rows[3].conversation_id.to_string());
}

#[test]
fn old_and_after_return_activity_do_not_count() {
    let rows = [waiting(31), waiting(1)];

    assert!(changed_chats(&[], &rows, NOW - 30 * MINUTE, NOW - 2 * MINUTE).is_empty());
}

#[test]
fn read_output_can_finish_and_old_output_does_not() {
    let before = chat(31);
    let mut after = before.clone();
    after.last_activity_at = chat(1).last_activity_at;
    assert!(changed_chats(from_ref(&before), from_ref(&after), NOW - 30 * MINUTE, NOW).is_empty());
    after.output_seq += 1;
    after.marks.seen_seq = after.output_seq;
    let entries = changed_chats(&[before], &[after], NOW - 30 * MINUTE, NOW);

    assert_eq!(entries[0].reason, AwayReason::Finished);
}

#[test]
fn shelf_return_counts_and_status_takes_precedence() {
    let before = snoozed_until(chat(31), Some(NOW - MINUTE));
    let mut after = before.clone();
    let entries = changed_chats(from_ref(&before), from_ref(&after), NOW - 30 * MINUTE, NOW);
    assert_eq!(entries[0].reason, AwayReason::Back);
    after.status = ConversationStatus::NeedsAttention;
    after.attention = waiting(1).attention;
    after.last_activity_at = chat(1).last_activity_at;
    let entries = changed_chats(&[before], &[after], NOW - 30 * MINUTE, NOW);
    assert_eq!(entries[0].reason, AwayReason::Asked);
}

#[test]
fn label_reads_hours_and_minutes() {
    assert_eq!(away_label(NOW, NOW + 134 * MINUTE), "2h 14m");
    assert_eq!(away_label(NOW, NOW + 121 * MINUTE), "2h 01m");
    assert_eq!(away_label(NOW, NOW + 45 * MINUTE), "45m");
    assert_eq!(away_label(NOW, NOW - MINUTE), "0m");
}

#[test]
fn summary_counts_and_keeps_walk_order() {
    let rows = [unread(9), waiting(4), waiting(2)];
    let entries = changed_chats(&rows, &rows, NOW - 60 * MINUTE, NOW);
    let summary = summary_of(&entries, NOW - 134 * MINUTE, NOW).unwrap();

    assert_eq!((summary.needs_you, summary.failed), (2, 0));
    assert_eq!(summary.stops.len(), 3);
    assert_eq!(summary.stops[0].reason, AwayReason::Asked);
    assert_eq!(summary.stops[2].reason, AwayReason::Finished);
    assert_eq!(summary.label, "2h 14m");
    assert!(summary_of(&[], NOW - 60 * MINUTE, NOW).is_none());
}
