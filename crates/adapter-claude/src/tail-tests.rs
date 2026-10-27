use std::io::Cursor;

use zenro_contract::adapter::CutError;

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

    assert_eq!(find_tail(transcript(&lines), RUN), Ok("s1".to_owned()));
}

#[test]
fn a_turn_that_ended_on_its_prompt_is_its_own_tail() {
    let lines = [
        entry("assistant", "a1", None),
        entry("user", RUN, Some("a1")),
    ];

    assert_eq!(find_tail(transcript(&lines), RUN), Ok(RUN.to_owned()));
}

#[test]
fn sub_agent_entries_after_the_turn_are_not_the_tail() {
    let lines = [
        entry("user", RUN, None),
        entry("assistant", "a2", Some(RUN)),
        side("sc1", "a2"),
    ];

    assert_eq!(find_tail(transcript(&lines), RUN), Ok("a2".to_owned()));
}

#[test]
fn a_message_that_does_not_descend_from_the_prompt_is_not_the_tail() {
    let lines = [
        entry("user", RUN, None),
        entry("assistant", "a2", Some(RUN)),
        entry("assistant", "stray", Some("elsewhere")),
    ];

    assert_eq!(find_tail(transcript(&lines), RUN), Ok("a2".to_owned()));
}

#[test]
fn unparseable_lines_are_skipped_not_fatal() {
    let lines = [
        entry("user", RUN, None),
        "not json at all".to_owned(),
        entry("assistant", "a2", Some(RUN)),
    ];

    assert_eq!(find_tail(transcript(&lines), RUN), Ok("a2".to_owned()));
}

#[test]
fn a_prompt_missing_from_history_says_so() {
    let lines = [entry("user", "u1", None)];

    assert!(matches!(
        find_tail(transcript(&lines), RUN),
        Err(CutError::NotFound(_))
    ));
}
