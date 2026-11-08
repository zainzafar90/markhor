/* cases from T3 Code (MIT): AgentSessionScanner codex title tests */
#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::session_store::SessionStore;

use crate::session_test_home::{CURRENT, Home, IDS, home, query, store, write_rollout};
use crate::session_title::without_preamble;

fn write_index(home: &Home, lines: &[String]) {
    std::fs::write(
        home.root.join("session_index.jsonl"),
        format!("{}\n", lines.join("\n")),
    )
    .unwrap();
}

fn named(id: &str, name: &str) -> String {
    serde_json::json!({ "id": id, "thread_name": name, "updated_at": "2026-10-20T09:00:00Z" })
        .to_string()
}

#[test]
fn the_newest_nonempty_name_in_the_index_titles_the_listing_and_the_import() {
    let home = home();

    write_rollout(&home, &home.project, IDS[0], CURRENT, 10);
    write_index(
        &home,
        &[
            named(IDS[0], "First name"),
            named(IDS[1], "Another chat"),
            named(IDS[0], "Renamed chat"),
            "not json".to_owned(),
            named(IDS[0], "   "),
        ],
    );

    let store = store(&home);
    let rows = store.list(&query(&home, 50)).unwrap().sessions;
    let tail = store
        .read(&rows[0].native_session_id, &[home.project])
        .unwrap();

    assert_eq!(rows[0].title, "Renamed chat");
    assert_eq!(rows[0].preview.as_deref(), Some("Rename the config loader"));
    assert_eq!(tail.title, "Renamed chat");
}

#[test]
fn a_session_the_index_does_not_name_keeps_its_first_prompt() {
    let home = home();

    write_rollout(&home, &home.project, IDS[0], CURRENT, 10);
    write_index(&home, &[named(IDS[1], "Someone else")]);

    let rows = store(&home).list(&query(&home, 50)).unwrap().sessions;

    assert_eq!(rows[0].title, "Rename the config loader");
}

#[test]
fn a_name_older_than_the_last_megabyte_of_the_index_is_not_read() {
    let home = home();
    let filler = named("filler", &"x".repeat(900));
    let mut lines = vec![named(IDS[0], "Too old")];

    lines.extend(std::iter::repeat_n(filler, 1_300));
    write_rollout(&home, &home.project, IDS[0], CURRENT, 10);
    write_index(&home, &lines);

    let rows = store(&home).list(&query(&home, 50)).unwrap().sessions;

    assert_eq!(rows[0].title, "Rename the config loader");
}

#[test]
fn setup_blocks_before_the_request_are_not_the_title() {
    let text = "<environment_context>\n  <cwd>/w</cwd>\n</environment_context>\n\
                # AGENTS.md instructions for /w\n\n\
                <INSTRUCTIONS>\nBe brief.\n</INSTRUCTIONS>\n\
                ## My request for Codex:\nFix the flaky test";

    assert_eq!(without_preamble(text).trim(), "Fix the flaky test");
}

#[test]
fn a_prompt_without_setup_blocks_is_unchanged() {
    assert_eq!(without_preamble("Fix the build"), "Fix the build");
    assert_eq!(
        without_preamble("use <environment_context> here"),
        "use <environment_context> here"
    );
}

#[test]
fn an_unclosed_block_is_left_alone() {
    let text = "<environment_context>\nno end";

    assert_eq!(without_preamble(text), text);
}

#[test]
fn a_block_with_attributes_is_stripped() {
    let text = "<in-app-browser-context url=\"x\">page</in-app-browser-context>\nOpen the docs";

    assert_eq!(without_preamble(text).trim(), "Open the docs");
}
