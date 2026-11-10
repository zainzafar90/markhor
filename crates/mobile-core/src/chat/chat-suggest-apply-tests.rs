use super::*;
use crate::ffi::ffi_records_suggest::TriggerKind;

fn found(start: u32, end: u32) -> ComposerTrigger {
    ComposerTrigger {
        kind: TriggerKind::Mention,
        query: String::new(),
        start,
        end,
        at_start: false,
    }
}

#[test]
fn a_pick_replaces_the_token_and_moves_the_caret_after_it() {
    let done = apply("read @sr please", &found(5, 8), "@src/ ");

    assert_eq!(done.text, "read @src/  please");
    assert_eq!(done.caret, 11);
}

#[test]
fn wide_characters_count_as_two_units() {
    let done = apply("\u{1F600} @a", &found(3, 5), "@a.rs ");

    assert_eq!(done.text, "\u{1F600} @a.rs ");
    assert_eq!(done.caret, 9);
}
