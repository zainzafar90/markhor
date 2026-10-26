#![allow(clippy::unwrap_used)]

use super::*;

fn chat(byte: u8) -> ConversationId {
    ConversationId(uuid::Uuid::from_bytes([byte; 16]))
}

#[test]
fn a_seventh_new_chat_in_one_minute_is_refused() {
    let windows = CallWindows::default();
    let start = Instant::now();

    for _ in 0..CREATES_PER_MINUTE {
        assert!(windows.admit_at(chat(1), Budget::Creates, start).is_ok());
    }

    let refused = windows
        .admit_at(chat(1), Budget::Creates, start)
        .unwrap_err();

    assert_eq!(refused.retry_after_secs, 60);
}

#[test]
fn the_window_frees_a_slot_after_a_minute() {
    let windows = CallWindows::default();
    let start = Instant::now();

    for _ in 0..CREATES_PER_MINUTE {
        windows.admit_at(chat(1), Budget::Creates, start).unwrap();
    }

    let later = start + Duration::from_secs(61);

    assert!(windows.admit_at(chat(1), Budget::Creates, later).is_ok());
}

#[test]
fn one_chat_using_its_budget_leaves_another_chat_free() {
    let windows = CallWindows::default();
    let start = Instant::now();

    for _ in 0..CREATES_PER_MINUTE {
        windows.admit_at(chat(1), Budget::Creates, start).unwrap();
    }

    assert!(windows.admit_at(chat(2), Budget::Creates, start).is_ok());
    assert!(windows.admit_at(chat(1), Budget::Calls, start).is_ok());
}

#[test]
fn only_the_first_refusal_in_a_window_asks_to_be_journaled() {
    let windows = CallWindows::default();
    let start = Instant::now();

    for _ in 0..CALLS_PER_MINUTE {
        windows.admit_at(chat(1), Budget::Calls, start).unwrap();
    }

    let first = windows.admit_at(chat(1), Budget::Calls, start).unwrap_err();
    let second = windows.admit_at(chat(1), Budget::Calls, start).unwrap_err();

    assert!(first.first);
    assert!(!second.first);
}
