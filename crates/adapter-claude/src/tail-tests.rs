use std::io::Cursor;

use markhor_contract::adapter::CutError;

use super::find_tail;

const RUN: &str = "7e96b666-c40f-401a-9ff2-4665cccc0a0e";

fn transcript(lines: &[String]) -> Cursor<Vec<u8>> {
    Cursor::new(lines.join("\n").into_bytes())
}

fn entry(kind: &str, uuid: &str, parent: Option<&str>) -> String {
    let parent = parent.map_or("null".to_owned(), |parent| format!("\"{parent}\""));

    format!(
        "{{\"type\":\"{kind}\",\"uuid\":\"{uuid}\",\"parentUuid\":{parent},\"isSidechain\":false}}"
    )
}

fn side(uuid: &str, parent: &str) -> String {
    format!(
        "{{\"type\":\"assistant\",\"uuid\":\"{uuid}\",\"parentUuid\":\"{parent}\",\"isSidechain\":true}}"
    )
}

fn tail(lines: &[String], later: &[String]) -> Result<String, CutError> {
    find_tail(transcript(lines), RUN, later)
}

#[test]
fn the_tail_is_the_last_message_of_the_turn_past_attachments_and_bare_lines() {
    let lines = [
        entry("user", "u1", None),
        entry("assistant", "a1", Some("u1")),
        entry("user", RUN, Some("a1")),
        entry("assistant", "a2", Some(RUN)),
        entry("system", "s1", Some("a2")),
        entry("attachment", "t1", Some("s1")),
        "{\"type\":\"last-prompt\"}".to_owned(),
    ];

    assert_eq!(tail(&lines, &[]), Ok("s1".to_owned()));
}

#[test]
fn a_turn_that_ended_on_its_prompt_is_its_own_tail() {
    let lines = [
        entry("assistant", "a1", None),
        entry("user", RUN, Some("a1")),
    ];

    assert_eq!(tail(&lines, &[]), Ok(RUN.to_owned()));
}

#[test]
fn sub_agent_entries_after_the_turn_are_not_the_tail() {
    let lines = [
        entry("user", RUN, None),
        entry("assistant", "a2", Some(RUN)),
        side("sc1", "a2"),
    ];

    assert_eq!(tail(&lines, &[]), Ok("a2".to_owned()));
}

#[test]
fn a_message_that_does_not_descend_from_the_prompt_is_not_the_tail() {
    let lines = [
        entry("user", RUN, None),
        entry("assistant", "a2", Some(RUN)),
        entry("assistant", "stray", Some("elsewhere")),
    ];

    assert_eq!(tail(&lines, &[]), Ok("a2".to_owned()));
}

#[test]
fn a_later_run_hidden_in_the_same_session_ends_the_turn() {
    let later = ["c1".to_owned()];
    let lines = [
        entry("user", RUN, None),
        entry("assistant", "a2", Some(RUN)),
        entry("user", "c1", Some("a2")),
        entry("assistant", "c2", Some("c1")),
    ];

    assert_eq!(tail(&lines, &later), Ok("a2".to_owned()));
}

#[test]
fn a_broken_line_before_the_turn_is_skipped() {
    let lines = [
        "not json at all".to_owned(),
        entry("user", RUN, None),
        entry("assistant", "a2", Some(RUN)),
    ];

    assert_eq!(tail(&lines, &[]), Ok("a2".to_owned()));
}

#[test]
fn a_broken_record_inside_the_turn_is_an_error_not_an_earlier_tail() {
    let lines = [
        entry("user", RUN, None),
        "{\"type\":\"assistant\",\"uuid\":\"a2\",\"par".to_owned(),
    ];

    assert!(matches!(tail(&lines, &[]), Err(CutError::Unreadable(_))));
}

#[test]
fn a_valid_record_with_a_numeric_uuid_inside_the_turn_is_an_error() {
    let lines = [
        entry("user", RUN, None),
        entry("assistant", "a2", Some(RUN)),
        "{\"type\":\"assistant\",\"uuid\":7,\"parentUuid\":\"a2\",\"isSidechain\":false}"
            .to_owned(),
    ];

    assert!(matches!(tail(&lines, &[]), Err(CutError::Unreadable(_))));
}

#[test]
fn a_prompt_missing_from_history_says_so() {
    let lines = [entry("user", "u1", None)];

    assert!(matches!(tail(&lines, &[]), Err(CutError::NotFound(_))));
}
