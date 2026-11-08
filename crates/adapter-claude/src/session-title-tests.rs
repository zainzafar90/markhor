#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::session_store::SessionStore;

use crate::session_test_home::{IDS, home, query, store, write_session};

const USER: &str =
    r#"{"type":"user","cwd":"__CWD__","message":{"role":"user","content":"Fix the login"}}"#;
const AI: &str = r#"{"type":"ai-title","aiTitle":"Generated title"}"#;
const HIDDEN_AI: &str = r#"{"type":"ai-title","isSidechain":true,"aiTitle":"Side title"}"#;

fn title_of(lines: &[&str]) -> String {
    let home = home();

    write_session(&home, &home.project, IDS[0], &lines.join("\n"), 1);

    store(&home)
        .list(&query(&home, 5))
        .unwrap()
        .sessions
        .remove(0)
        .title
}

fn custom(title: &str) -> String {
    format!(r#"{{"type":"custom-title","customTitle":"{title}"}}"#)
}

#[test]
fn a_rename_beats_the_ai_title_flushed_after_it() {
    let rename = custom("Refactor auth");

    assert_eq!(title_of(&[USER, &rename, AI]), "Refactor auth");
}

#[test]
fn clearing_the_rename_falls_back_to_the_ai_title() {
    let (rename, cleared) = (custom("Refactor auth"), custom(""));

    assert_eq!(
        title_of(&[USER, &rename, AI, &cleared, AI]),
        "Generated title"
    );
}

#[test]
fn hidden_records_never_title_the_session() {
    let hidden = r#"{"type":"custom-title","isMeta":true,"customTitle":"Meta"}"#;

    assert_eq!(title_of(&[USER, hidden, HIDDEN_AI]), "Fix the login");
}

#[test]
fn no_title_record_falls_back_to_the_first_user_message() {
    let meta = r#"{"type":"user","isMeta":true,"message":{"role":"user","content":"Injected"}}"#;

    assert_eq!(title_of(&[meta, USER]), "Fix the login");
}
