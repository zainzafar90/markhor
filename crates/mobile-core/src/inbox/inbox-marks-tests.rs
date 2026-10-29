use super::*;
use crate::inbox::inbox_kit::{MINUTE, NOW, chat, snoozed_until, unread, waiting};

const DAY: i64 = 24 * 60 * MINUTE;

#[test]
fn a_chat_is_unread_only_when_its_output_is_newer_than_the_shared_seen_point() {
    assert!(is_unread(&unread(5)));
    assert!(!is_unread(&chat(5)));
}

#[test]
fn a_snooze_hides_until_newer_output_or_its_wake_time_whichever_comes_first() {
    let until_activity = snoozed_until(chat(5), None);
    let until_later = snoozed_until(chat(5), Some(NOW + 1_000));

    assert!(is_snoozed(&until_activity.marks, 10, NOW));
    assert!(!is_snoozed(&until_activity.marks, 11, NOW));
    assert!(is_snoozed(&until_later.marks, 10, NOW));
    assert!(!is_snoozed(&until_later.marks, 10, NOW + 1_000));
    assert!(!is_snoozed(&chat(5).marks, 10, NOW));
}

#[test]
fn an_unreadable_wake_time_shows_the_chat_rather_than_hiding_it_forever() {
    let mut hidden = snoozed_until(chat(5), None);

    hidden.marks.snooze.as_mut().unwrap().until = Some("soon".into());

    assert!(!is_snoozed(&hidden.marks, 10, NOW));
}

#[test]
fn a_chat_settles_when_idle_read_needing_nothing_and_quiet_for_three_days() {
    let days = |n: i64| n * DAY / MINUTE;

    assert!(is_settled(&chat(days(3) + 1), NOW));
    assert!(!is_settled(&chat(days(3) - 1), NOW));
    assert!(!is_settled(&unread(days(4)), NOW));
    assert!(!is_settled(&waiting(days(4)), NOW));

    let mut garbled = chat(days(4));

    garbled.last_activity_at = "not a date".into();

    assert!(!is_settled(&garbled, NOW));
}

#[test]
fn the_phone_inbox_keeps_recent_and_unread_chats_and_shelves_the_quiet_ones() {
    assert!(is_live(&chat(30), NOW));
    assert!(is_live(&unread(600), NOW));
    assert!(is_live(&waiting(600), NOW));
    assert!(!is_live(&chat(121), NOW));
    assert!(!is_live(&snoozed_until(chat(5), None), NOW));
}

#[test]
fn a_pinned_quiet_chat_stays_and_a_helper_chat_hides_until_it_needs_you() {
    let mut pinned = chat(600);

    pinned.marks.pinned = true;
    assert!(is_live(&pinned, NOW));

    let mut helper = chat(5);

    helper.started_by = Some(helper.conversation_id);
    assert!(!is_live(&helper, NOW));

    let mut asking = waiting(5);

    asking.started_by = Some(asking.conversation_id);
    assert!(is_live(&asking, NOW));
}

#[test]
fn a_snooze_whose_wake_time_passed_brings_the_chat_back() {
    let woken = snoozed_until(chat(600), Some(NOW - 1));

    assert!(is_live(&woken, NOW));
}
