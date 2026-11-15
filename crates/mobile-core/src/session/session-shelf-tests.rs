use markhor_contract::block::{ConversationStatus, ConversationSummary};
use markhor_contract::ids::ConversationId;

use super::session_demo_kit::demo;
use crate::ffi::ffi_records_shelf::ShelfRule;
use crate::session::session_clock::now_ms;
use crate::session::session_core::Session;

const DAY_SECS: i64 = 24 * 60 * 60;

fn old_chat(base: &ConversationSummary, days: i64) -> ConversationSummary {
    let mut chat = base.clone();

    chat.conversation_id = ConversationId::new_v7();
    chat.status = ConversationStatus::Idle;
    chat.attention = None;
    chat.output_seq = 10;
    chat.marks.seen_seq = 10;
    chat.marks.pinned = false;
    chat.marks.snooze = None;
    chat.open_pr = false;
    chat.started_by = None;
    chat.last_activity_at =
        markhor_contract::usage_limits::rfc3339_from_unix(now_ms() / 1_000 - days * DAY_SECS)
            .unwrap();

    chat
}

fn add_old_chat(session: &Session) -> String {
    let mut state = session.lock();
    let old = old_chat(&state.chats[0], 10);
    let id = old.conversation_id.to_string();

    state.chats.push(old);

    id
}

fn on_deck(session: &Session, id: &str) -> bool {
    session
        .lock()
        .snapshot(now_ms())
        .cards
        .iter()
        .any(|card| card.id == id)
}

#[tokio::test]
async fn the_rule_moves_an_old_chat_and_a_repeat_changes_nothing() {
    let session = demo().await;
    let id = add_old_chat(&session);
    let before = session.lock().revision;
    let never = ShelfRule {
        after_days: None,
        ..ShelfRule::default()
    };

    assert!(!on_deck(&session, &id));

    session.set_shelf_rule(never.clone());
    assert!(on_deck(&session, &id));
    assert_eq!(session.lock().revision, before + 1);

    session.set_shelf_rule(never);
    assert_eq!(session.lock().revision, before + 1);

    session.set_shelf_rule(ShelfRule::default());
    assert!(!on_deck(&session, &id));
}

#[tokio::test]
async fn a_kept_chat_stays_on_the_deck() {
    let session = demo().await;
    let id = add_old_chat(&session);

    session.set_shelf_rule(ShelfRule::default());
    assert!(!on_deck(&session, &id));

    session.lock().chats.last_mut().unwrap().marks.keep_on_deck = true;
    assert!(on_deck(&session, &id));
}

#[tokio::test]
async fn an_open_pr_chat_stays_until_that_setting_is_off() {
    let session = demo().await;
    let id = add_old_chat(&session);

    session.lock().chats.last_mut().unwrap().open_pr = true;
    assert!(on_deck(&session, &id));

    session.set_shelf_rule(ShelfRule {
        keep_open_prs: false,
        ..ShelfRule::default()
    });
    assert!(!on_deck(&session, &id));
}
