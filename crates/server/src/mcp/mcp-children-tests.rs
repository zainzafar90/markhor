#![allow(clippy::unwrap_used)]

use uuid::Uuid;

use super::*;
use crate::store::open::open_writer;

fn chat(byte: u8) -> ConversationId {
    ConversationId(Uuid::from_bytes([byte; 16]))
}

fn conn() -> (Connection, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (conn, _) = open_writer(&dir.path().join("markhor.sqlite3")).unwrap();

    (conn, dir)
}

#[test]
fn a_parent_owns_only_the_chats_it_started() {
    let (conn, _dir) = conn();

    record_creation(&conn, &chat(2).to_string(), chat(1), "chat", 100).unwrap();

    assert!(require_own_child(&conn, chat(1), chat(2)).is_ok());
    assert!(require_own_child(&conn, chat(3), chat(2)).is_err());
    assert!(require_own_child(&conn, chat(1), chat(9)).is_err());
}

#[test]
fn a_stranger_and_a_missing_chat_get_the_same_refusal() {
    let (conn, _dir) = conn();

    record_creation(&conn, &chat(2).to_string(), chat(1), "chat", 100).unwrap();

    let stranger = require_own_child(&conn, chat(3), chat(2)).unwrap_err();
    let missing = require_own_child(&conn, chat(3), chat(9)).unwrap_err();

    assert_eq!(stranger.to_string(), missing.to_string());
}

#[test]
fn creations_older_than_a_day_stop_counting() {
    let (conn, _dir) = conn();
    let now = 1_000_000;

    record_creation(&conn, "old", chat(1), "chat", now - DAY_SECONDS - 1).unwrap();
    record_creation(&conn, "new", chat(1), "chat", now - 10).unwrap();
    record_creation(&conn, "task", chat(1), "task", now - 10).unwrap();

    assert_eq!(made_today(&conn, chat(1), "chat", now).unwrap(), 1);
    assert_eq!(made_today(&conn, chat(1), "task", now).unwrap(), 1);
    assert_eq!(made_today(&conn, chat(2), "chat", now).unwrap(), 0);
}

#[test]
fn recording_the_same_result_twice_keeps_the_first_parent() {
    let (conn, _dir) = conn();

    record_creation(&conn, "r", chat(1), "chat", 1).unwrap();
    record_creation(&conn, "r", chat(2), "chat", 2).unwrap();

    assert_eq!(
        started_by(&conn, ConversationId(Uuid::nil())).unwrap(),
        None
    );
    assert_eq!(made_today(&conn, chat(1), "chat", 3).unwrap(), 1);
    assert_eq!(made_today(&conn, chat(2), "chat", 3).unwrap(), 0);
}
