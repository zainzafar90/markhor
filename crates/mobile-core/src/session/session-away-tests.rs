use super::*;
use crate::cache::{cache_away, cache_away_window};
use crate::inbox::inbox_kit::NOW;
use crate::session::session_check_kit::{MemVault, client, pairing, save_pairing, stub};
use crate::session::session_demo_kit::demo;

#[tokio::test]
async fn demo_away_shows_a_row_and_done_clears_it() {
    let session = demo().await;

    assert!(session.lock().snapshot(NOW).away.is_none());
    session.fake_away(134);

    let away = session.lock().snapshot(now_ms()).away;

    assert_eq!(
        away.as_ref().map(|each| each.label.as_str()),
        Some("2h 14m")
    );
    assert!(away.is_some_and(|each| !each.stops.is_empty()));
    session.dismiss_away();
    assert!(session.lock().snapshot(NOW).away.is_none());
}

fn chat_at(ago_minutes: i64, seq: u64) -> markhor_contract::block::ConversationSummary {
    let mut each = crate::inbox::inbox_kit::chat(0);

    each.output_seq = seq;
    each.marks.seen_seq = seq;
    each.last_activity_at =
        markhor_contract::usage_limits::rfc3339_from_unix(now_ms() / 1_000 - ago_minutes * 60)
            .unwrap();

    each
}

#[tokio::test]
async fn a_killed_app_compares_against_the_chats_saved_at_departure() {
    let dir = tempfile::tempdir().unwrap();
    let vault = std::sync::Arc::new(MemVault::default());
    let paired = pairing("https://a.test");
    let (script, _) = stub(None);
    let session = client(dir.path(), &vault, &paired, script);
    let path = dir.path().to_str().unwrap();
    let before = chat_at(100, 10);
    let mut after = before.clone();

    save_pairing(&vault, &paired);
    cache_away::save(path, &paired.pairing_id, now_ms() - 90 * 60_000, &[before]).unwrap();
    after.output_seq = 11;
    after.marks.seen_seq = 11;
    after.last_activity_at = chat_at(50, 11).last_activity_at;
    session.lock().chats = vec![after];
    session.note_return();

    let away = session.lock().snapshot(now_ms()).away;

    assert_eq!(away.map(|each| each.stops.len()), Some(1));
}

#[tokio::test]
async fn input_right_after_start_opens_nothing() {
    let session = demo().await;

    session.note_input();
    assert!(session.lock().snapshot(now_ms()).away.is_none());
}

#[tokio::test]
async fn the_window_survives_a_second_kill_until_it_is_dismissed() {
    let dir = tempfile::tempdir().unwrap();
    let vault = std::sync::Arc::new(MemVault::default());
    let paired = pairing("https://a.test");
    let (script, _) = stub(None);
    let session = client(dir.path(), &vault, &paired, script);
    let path = dir.path().to_str().unwrap();
    let before = chat_at(100, 10);
    let mut after = before.clone();

    save_pairing(&vault, &paired);
    cache_away::save(path, &paired.pairing_id, now_ms() - 90 * 60_000, &[before]).unwrap();
    after.output_seq = 11;
    after.marks.seen_seq = 11;
    after.last_activity_at = chat_at(50, 11).last_activity_at;
    session.lock().chats = vec![after.clone()];
    session.note_return();
    drop(session);

    let (script, _) = stub(None);
    let relaunched = client(dir.path(), &vault, &paired, script);

    relaunched.lock().chats = vec![after];
    relaunched.note_return();

    let stops = |each: &crate::session::session_core::Session| {
        each.lock()
            .snapshot(now_ms())
            .away
            .map(|away| away.stops.len())
    };

    assert_eq!(stops(&relaunched), Some(1), "still there after the kill");
    relaunched.dismiss_away();
    assert!(!dir.path().join(cache_away_window::FILE).exists());
    assert_eq!(stops(&relaunched), None);
}

#[tokio::test]
async fn an_unshelve_done_while_the_app_was_killed_shows_as_back() {
    let dir = tempfile::tempdir().unwrap();
    let vault = std::sync::Arc::new(MemVault::default());
    let paired = pairing("https://a.test");
    let (script, _) = stub(None);
    let session = client(dir.path(), &vault, &paired, script);
    let path = dir.path().to_str().unwrap();
    let shelved = crate::inbox::inbox_kit::snoozed_until(chat_at(100, 10), None);
    let mut cleared = shelved.clone();

    cleared.marks.snooze = None;
    save_pairing(&vault, &paired);
    cache_away::save(path, &paired.pairing_id, now_ms() - 90 * 60_000, &[shelved]).unwrap();
    session.lock().chats = vec![cleared];
    session.note_return();

    let away = session.lock().snapshot(now_ms()).away.unwrap();

    assert_eq!(away.stops.len(), 1);
    assert_eq!(
        away.stops[0].reason,
        crate::ffi::ffi_records_inbox::AwayReason::Back
    );
}
