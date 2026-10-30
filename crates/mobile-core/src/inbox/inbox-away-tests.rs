use std::slice::from_ref;

use markhor_contract::block::ConversationStatus;
use markhor_contract::conversation_outcome::LastRunOutcome;
use markhor_contract::event::RunEndStatus;

use super::*;
use crate::inbox::inbox_kit::{MINUTE, NOW, chat, snoozed_until, unread, waiting};

fn changed(
    before: &[ConversationSummary],
    after: &[ConversationSummary],
    since: i64,
    until: i64,
) -> Vec<AwayEntry> {
    changed_chats(before, after, since, until, &BackTimes::new())
}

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
    let entries = changed(&rows, &rows, NOW - 30 * MINUTE, NOW);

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

    assert!(changed(&[], &rows, NOW - 30 * MINUTE, NOW - 2 * MINUTE).is_empty());
}

#[test]
fn read_output_can_finish_and_old_output_does_not() {
    let before = chat(31);
    let mut after = before.clone();
    after.last_activity_at = chat(1).last_activity_at;
    assert!(changed(from_ref(&before), from_ref(&after), NOW - 30 * MINUTE, NOW).is_empty());
    after.output_seq += 1;
    after.marks.seen_seq = after.output_seq;
    let entries = changed(&[before], &[after], NOW - 30 * MINUTE, NOW);

    assert_eq!(entries[0].reason, AwayReason::Finished);
}

#[test]
fn shelf_return_counts_and_status_takes_precedence() {
    let before = snoozed_until(chat(31), Some(NOW - MINUTE));
    let mut after = before.clone();
    let entries = changed(from_ref(&before), from_ref(&after), NOW - 30 * MINUTE, NOW);
    assert_eq!(entries[0].reason, AwayReason::Back);
    after.status = ConversationStatus::NeedsAttention;
    after.attention = waiting(1).attention;
    after.last_activity_at = chat(1).last_activity_at;
    let entries = changed(&[before], &[after], NOW - 30 * MINUTE, NOW);
    assert_eq!(entries[0].reason, AwayReason::Asked);
}

#[test]
fn a_manual_unshelve_counts_only_when_it_happened_inside_the_break() {
    let before = snoozed_until(chat(31), None);
    let after = chat(31);
    let (since, until) = (NOW - 30 * MINUTE, NOW);
    let at = |ms| BackTimes::from([(after.conversation_id, ms)]);
    let mut moved = before.clone();

    moved.conversation_id = after.conversation_id;

    let reason = |ms: Option<i64>| {
        let times = ms.map_or_else(BackTimes::new, at);

        changed_chats(from_ref(&moved), from_ref(&after), since, until, &times)
    };

    assert_eq!(reason(Some(NOW - 10 * MINUTE))[0].reason, AwayReason::Back);
    assert!(reason(Some(NOW + 5 * MINUTE)).is_empty(), "after the break");
    assert!(reason(Some(since - MINUTE)).is_empty(), "before the break");
    assert!(reason(None).is_empty(), "never seen, no timed wake");
}

#[test]
fn a_timed_wake_inside_the_break_counts_even_when_seen_after_it() {
    let before = snoozed_until(chat(31), Some(NOW - 10 * MINUTE));
    let mut after = chat(31);

    after.conversation_id = before.conversation_id;

    let seen_later = BackTimes::from([(after.conversation_id, NOW + 5 * MINUTE)]);
    let entries = changed_chats(
        from_ref(&before),
        from_ref(&after),
        NOW - 30 * MINUTE,
        NOW,
        &seen_later,
    );

    assert_eq!(entries[0].reason, AwayReason::Back);
}

#[test]
fn found_entries_outlive_the_chat_moving_on() {
    let waiting_chat = waiting(10);
    let mut found = changed(
        from_ref(&waiting_chat),
        from_ref(&waiting_chat),
        NOW - 60 * MINUTE,
        NOW,
    );
    let mut later = waiting_chat.clone();

    later.last_activity_at = chat(-5).last_activity_at;

    let fresh = changed(
        from_ref(&waiting_chat),
        from_ref(&later),
        NOW - 60 * MINUTE,
        NOW,
    );

    assert!(fresh.is_empty(), "past the end of the window");
    merge_found(&mut found, fresh);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].reason, AwayReason::Asked);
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
    let entries = changed(&rows, &rows, NOW - 60 * MINUTE, NOW);
    let summary = summary_of(&entries, NOW - 134 * MINUTE, NOW).unwrap();

    assert_eq!((summary.needs_you, summary.failed), (2, 0));
    assert_eq!(summary.stops.len(), 3);
    assert_eq!(summary.stops[0].reason, AwayReason::Asked);
    assert_eq!(summary.stops[2].reason, AwayReason::Finished);
    assert_eq!(summary.label, "2h 14m");
    assert!(summary_of(&[], NOW - 60 * MINUTE, NOW).is_none());
}
