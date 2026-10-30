use std::io::Cursor;

use markhor_contract::adapter::CutError;

use super::find_cut;

const RUN: &str = "7e96b666-c40f-401a-9ff2-4665cccc0a0e";

fn transcript(lines: &[&str]) -> Cursor<Vec<u8>> {
    Cursor::new(lines.join("\n").into_bytes())
}

fn entry(kind: &str, uuid: &str, parent: Option<&str>) -> String {
    let parent = parent.map_or("null".to_owned(), |parent| format!("\"{parent}\""));

    format!(
        "{{\"type\":\"{kind}\",\"uuid\":\"{uuid}\",\"parentUuid\":{parent},\"isSidechain\":false}}"
    )
}

#[test]
fn the_cut_is_the_message_before_the_prompt_even_across_attachments() {
    let lines = [
        entry("user", "u1", None),
        entry("assistant", "a1", Some("u1")),
        entry("attachment", "t1", Some("a1")),
        entry("user", RUN, Some("t1")),
    ];
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();

    assert_eq!(find_cut(transcript(&lines), RUN), Ok(Some("a1".to_owned())));
}

#[test]
fn a_system_entry_before_the_prompt_is_a_valid_cut() {
    let lines = [
        entry("assistant", "a1", None),
        entry("system", "s1", Some("a1")),
        entry("user", RUN, Some("s1")),
    ];
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();

    assert_eq!(find_cut(transcript(&lines), RUN), Ok(Some("s1".to_owned())));
}

#[test]
fn a_prompt_missing_from_history_says_so() {
    let lines = [entry("user", "u1", None)];
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();

    assert!(matches!(
        find_cut(transcript(&lines), RUN),
        Err(CutError::NotFound(_))
    ));
}

#[test]
fn a_prompt_with_nothing_before_it_is_not_a_cut() {
    let lines = [entry("user", RUN, None)];
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();

    assert!(matches!(
        find_cut(transcript(&lines), RUN),
        Err(CutError::NotFound(_))
    ));
}

#[test]
fn a_sub_agent_entry_with_the_same_uuid_is_not_a_target() {
    let side = format!(
        "{{\"type\":\"user\",\"uuid\":\"{RUN}\",\"parentUuid\":\"a1\",\"isSidechain\":true}}"
    );
    let lines = [entry("assistant", "a1", None), side];
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();

    assert!(matches!(
        find_cut(transcript(&lines), RUN),
        Err(CutError::NotFound(_))
    ));
}

#[test]
fn unparseable_lines_are_skipped_not_fatal() {
    let lines = [
        entry("assistant", "a1", None),
        "not json at all".to_owned(),
        entry("user", RUN, Some("a1")),
    ];
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();

    assert_eq!(find_cut(transcript(&lines), RUN), Ok(Some("a1".to_owned())));
}
