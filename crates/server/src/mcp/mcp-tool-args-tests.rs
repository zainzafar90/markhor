#![allow(clippy::unwrap_used)]

use super::*;

#[test]
fn a_key_with_a_slash_or_a_space_is_refused_so_ids_stay_plain() {
    assert!(check_key("retry-1.a:b_c").is_ok());
    assert!(check_key("a/b").is_err());
    assert!(check_key("a b").is_err());
    assert!(check_key("").is_err());
}

#[test]
fn a_key_longer_than_64_characters_is_refused() {
    assert!(check_key(&"k".repeat(64)).is_ok());
    assert!(check_key(&"k".repeat(65)).is_err());
}

#[test]
fn text_over_64_kib_is_refused_not_cut() {
    assert!(check_text("text", &"a".repeat(MAX_TEXT_BYTES)).is_ok());
    assert!(check_text("text", &"a".repeat(MAX_TEXT_BYTES + 1)).is_err());
}

#[test]
fn blank_text_and_nul_text_are_refused() {
    assert!(check_text("text", "  \n").is_err());
    assert!(check_text("text", "a\0b").is_err());
}

#[test]
fn a_chat_id_that_is_not_a_uuid_is_refused() {
    assert!(parse_chat("not-a-chat").is_err());
    assert!(parse_chat("01920000-0000-7000-8000-00000000c001").is_ok());
}

#[test]
fn an_unknown_argument_is_refused() {
    #[derive(Debug, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Args {
        #[allow(dead_code)]
        a: u8,
    }

    let refused = parse_args::<Args>(serde_json::json!({ "a": 1, "b": 2 }));

    assert!(refused.is_err());
}
