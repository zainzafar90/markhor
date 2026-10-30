#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Write;

use markhor_contract::session_import::{IMPORT_TAIL, IMPORT_TEXT_CAP, ImportedRole};
use markhor_contract::session_lines::{
    LINE_CAP, TailWindow, cap_text, each_line, first_line, head_lines, tail_lines,
};
use markhor_contract::session_store::{SessionCursor, is_uuid};

fn file_with(text: &str) -> tempfile::NamedTempFile {
    let mut file = tempfile::NamedTempFile::new().unwrap();

    file.write_all(text.as_bytes()).unwrap();
    file
}

#[test]
fn head_drops_the_line_cut_by_the_cap() {
    let file = file_with("aaaa\nbbbb\ncccc\n");

    assert_eq!(head_lines(file.path(), 7).unwrap(), ["aaaa"]);
    assert_eq!(head_lines(file.path(), 100).unwrap().len(), 3);
}

#[test]
fn tail_drops_the_line_cut_by_the_start() {
    let file = file_with("aaaa\nbbbb\ncccc\n");

    assert_eq!(tail_lines(file.path(), 7).unwrap(), ["cccc"]);
}

#[test]
fn an_oversized_line_is_skipped_without_losing_its_neighbours() {
    let huge = "x".repeat(LINE_CAP + 10);
    let file = file_with(&format!("first\n{huge}\nlast"));
    let mut seen = Vec::new();

    each_line(file.path(), |line| seen.push(line.to_owned())).unwrap();

    assert_eq!(seen, ["first", "last"]);
}

#[test]
fn window_keeps_the_last_messages_and_the_first_user_message() {
    let mut window = TailWindow::default();

    for turn in 0..300 {
        window.push(ImportedRole::User, &format!("ask {turn}"));
        window.push(ImportedRole::Assistant, &format!("reply {turn}"));
    }

    let (messages, total) = window.finish().unwrap();

    assert_eq!(total, 600);
    assert_eq!(messages.len(), IMPORT_TAIL + 1);
    assert_eq!(messages[0].text, "ask 0");
    assert_eq!(messages[1].text, "ask 200");
    assert_eq!(messages[IMPORT_TAIL].text, "reply 299");
}

#[test]
fn window_does_not_repeat_a_first_message_still_in_view() {
    let mut window = TailWindow::default();

    window.push(ImportedRole::Assistant, "hello");
    window.push(ImportedRole::User, "ask");

    let (messages, total) = window.finish().unwrap();

    assert_eq!(total, 2);
    assert_eq!(messages.len(), 2);
}

#[test]
fn consecutive_assistant_text_becomes_one_message() {
    let mut window = TailWindow::default();

    window.push(ImportedRole::User, "ask");
    window.push(ImportedRole::Assistant, "one");
    window.push(ImportedRole::Assistant, "two");

    let (messages, total) = window.finish().unwrap();

    assert_eq!(total, 2);
    assert_eq!(messages[1].text, "one\n\ntwo");
}

#[test]
fn a_session_without_user_text_has_no_window() {
    let mut window = TailWindow::default();

    window.push(ImportedRole::Assistant, "only me");
    window.push(ImportedRole::User, "   ");

    assert!(window.finish().is_none());
}

#[test]
fn long_text_is_capped_on_a_char_boundary() {
    let text = "é".repeat(IMPORT_TEXT_CAP);
    let capped = cap_text(&text, IMPORT_TEXT_CAP);

    assert!(capped.len() <= IMPORT_TEXT_CAP);
    assert!(text.starts_with(&capped));
}

#[test]
fn title_is_the_first_non_empty_line_cut_to_100_chars() {
    assert_eq!(first_line("\n  fix the bug\nmore"), "fix the bug");
    assert_eq!(first_line(&"a".repeat(300)).len(), 100);
}

#[test]
fn cursor_round_trips_and_orders_newest_first() {
    let cursor = SessionCursor::decode("200:b").unwrap();

    assert_eq!(cursor.encode(), "200:b");
    assert!(cursor.is_before(100, "z"));
    assert!(cursor.is_before(200, "a"));
    assert!(!cursor.is_before(200, "b"));
    assert!(SessionCursor::decode("nope").is_none());
}

#[test]
fn only_hyphenated_uuids_count_as_session_ids() {
    assert!(is_uuid("0195d1c6-3b3a-7c12-9f00-1a2b3c4d5e6f"));
    assert!(!is_uuid("0195d1c63b3a7c129f001a2b3c4d5e6f"));
    assert!(!is_uuid("../etc/passwd"));
}
