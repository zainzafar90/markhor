use super::*;
use crate::inbox::inbox_kit::{MINUTE, NOW, chat, snoozed_until, unread, waiting};

fn left(at: i64, chats: Vec<ConversationSummary>) -> Left {
    Left { at, chats }
}

#[test]
fn thirty_minutes_away_opens_a_window_and_less_does_not() {
    let chats = [waiting(4), unread(9)];
    let mut state = AwayState::default();

    state.leave(NOW - 29 * MINUTE, &[]);
    assert!(!state.come_back(NOW, None));
    assert!(state.summary(&chats, NOW).is_none());

    state.leave(NOW - 134 * MINUTE, &[]);
    assert!(state.come_back(NOW, None));

    let summary = state.summary(&chats, NOW).unwrap();

    assert_eq!(summary.label, "2h 14m");
    assert_eq!(summary.stops.len(), 2);
}

#[test]
fn the_first_leave_wins_and_a_killed_app_can_restore_it() {
    let mut state = AwayState::default();

    assert_eq!(state.leave(NOW - 60 * MINUTE, &[]).at, NOW - 60 * MINUTE);
    assert_eq!(state.leave(NOW - 10 * MINUTE, &[]).at, NOW - 60 * MINUTE);
    assert!(state.come_back(NOW, None));

    let mut cold = AwayState::default();

    assert!(cold.come_back(NOW, Some(left(NOW - 90 * MINUTE, Vec::new()))));
    assert!(!AwayState::default().come_back(NOW, None));
}

#[test]
fn a_restored_departure_snapshot_is_the_baseline_not_the_current_chats() {
    let before = chat(100);
    let mut after = before.clone();

    after.output_seq += 1;
    after.marks.seen_seq = after.output_seq;
    after.last_activity_at = chat(50).last_activity_at;

    let mut restored = AwayState::default();
    let mut refreshed = AwayState::default();

    restored.come_back(NOW, Some(left(NOW - 90 * MINUTE, vec![before])));
    refreshed.come_back(NOW, Some(left(NOW - 90 * MINUTE, vec![after.clone()])));

    assert_eq!(
        restored.summary(&[after.clone()], NOW).unwrap().stops.len(),
        1
    );
    assert!(refreshed.summary(&[after], NOW).is_none());
}

#[test]
fn found_entries_stay_until_dismissed_even_when_the_chat_moves_on() {
    let mut state = AwayState::default();
    let asked = waiting(10);
    let mut moved_on = asked.clone();

    moved_on.last_activity_at = chat(-5).last_activity_at;
    state.come_back(NOW, Some(left(NOW - 60 * MINUTE, Vec::new())));

    assert_eq!(state.summary(&[asked], NOW).unwrap().needs_you, 1);
    assert_eq!(
        state.summary(&[moved_on.clone()], NOW).unwrap().needs_you,
        1
    );
    state.dismiss();
    assert!(state.summary(&[moved_on], NOW).is_none());
}

#[test]
fn thirty_quiet_minutes_in_the_foreground_open_an_away_window() {
    let mut state = AwayState::default();
    let quiet = [chat(60)];
    let busy = [waiting(4)];

    assert!(!state.input(NOW - 40 * MINUTE, 1, &quiet));
    assert!(
        !state.input(NOW - 20 * MINUTE, 1, &quiet),
        "20 quiet minutes is not away"
    );
    assert!(
        state.input(NOW + 15 * MINUTE, 2, &busy),
        "35 quiet minutes is"
    );

    let summary = state.summary(&busy, NOW + 15 * MINUTE).unwrap();

    assert_eq!(summary.needs_you, 1);
    assert_eq!(summary.since_ms, NOW - 20 * MINUTE);
}

#[test]
fn the_window_compares_against_the_chats_at_the_last_input() {
    let mut state = AwayState::default();
    let before = chat(100);
    let mut after = before.clone();

    after.output_seq += 1;
    after.marks.seen_seq = after.output_seq;
    after.last_activity_at = chat(10).last_activity_at;
    state.input(NOW - 50 * MINUTE, 1, &[before]);

    assert!(state.input(NOW, 2, &[after.clone()]));
    assert_eq!(state.summary(&[after], NOW).unwrap().stops.len(), 1);
}

#[test]
fn coming_back_from_the_background_restarts_the_quiet_clock() {
    let mut state = AwayState::default();

    state.input(NOW - 200 * MINUTE, 1, &[]);
    state.leave(NOW - 100 * MINUTE, &[]);
    assert!(state.come_back(NOW, None));
    assert!(!state.input(NOW + MINUTE, 1, &[]), "no second window");
}

#[test]
fn a_chat_unshelved_by_hand_is_back_only_when_seen_inside_the_break() {
    let shelved = snoozed_until(chat(120), None);
    let mut open = shelved.clone();

    open.marks.snooze = None;

    let mut seen_inside = AwayState::default();

    seen_inside.summary(std::slice::from_ref(&shelved), NOW - 10 * MINUTE);
    seen_inside.summary(&[open.clone()], NOW - 5 * MINUTE);
    seen_inside.come_back(NOW, Some(left(NOW - 60 * MINUTE, vec![shelved.clone()])));

    let stops = seen_inside.summary(&[open.clone()], NOW).unwrap().stops;

    assert_eq!(
        stops[0].reason,
        crate::ffi::ffi_records_inbox::AwayReason::Back
    );

    let mut seen_after = AwayState::default();

    seen_after.summary(std::slice::from_ref(&shelved), NOW);
    seen_after.come_back(NOW, Some(left(NOW - 60 * MINUTE, vec![shelved])));
    assert!(seen_after.summary(&[open], NOW + 5 * MINUTE).is_none());
}
