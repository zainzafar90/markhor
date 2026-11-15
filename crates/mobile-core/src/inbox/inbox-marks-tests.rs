use super::*;
use crate::ffi::ffi_records_shelf::ShelfRule;
use crate::inbox::inbox_kit::{NOW, chat, snoozed_until, unread, waiting};

static RULE: std::sync::LazyLock<ShelfRule> = std::sync::LazyLock::new(ShelfRule::default);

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
fn the_phone_inbox_keeps_recent_and_unread_chats_and_shelves_the_old_ones() {
    let day = 24 * 60;

    assert!(is_live(&chat(30), NOW, &RULE));
    assert!(is_live(&unread(4 * day), NOW, &RULE));
    assert!(is_live(&waiting(4 * day), NOW, &RULE));
    assert!(is_live(&chat(121), NOW, &RULE));
    assert!(!is_live(&chat(3 * day + 1), NOW, &RULE));
    assert!(!is_live(&snoozed_until(chat(5), None), NOW, &RULE));
}

#[test]
fn a_pinned_quiet_chat_stays_and_a_helper_chat_hides_until_it_needs_you() {
    let mut pinned = chat(5_000);

    pinned.marks.pinned = true;
    assert!(is_live(&pinned, NOW, &RULE));

    let mut helper = chat(5);

    helper.started_by = Some(helper.conversation_id);
    assert!(!is_live(&helper, NOW, &RULE));

    let mut asking = waiting(5);

    asking.started_by = Some(asking.conversation_id);
    assert!(is_live(&asking, NOW, &RULE));
}

#[test]
fn a_snooze_whose_wake_time_passed_brings_the_chat_back() {
    let woken = snoozed_until(chat(5_000), Some(NOW - 1));

    assert!(is_live(&woken, NOW, &RULE));
}
