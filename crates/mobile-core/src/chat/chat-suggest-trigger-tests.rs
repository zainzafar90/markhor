use super::*;

fn at(text: &str) -> Option<ComposerTrigger> {
    let caret = u32::try_from(text.encode_utf16().count()).unwrap();

    find_trigger(text, caret, false)
}

#[test]
fn a_slash_at_the_start_offers_commands() {
    let found = at("/re").unwrap();

    assert_eq!(found.kind, TriggerKind::Slash);
    assert_eq!((found.query.as_str(), found.start, found.end), ("re", 0, 3));
    assert!(found.at_start);
}

#[test]
fn a_slash_mid_message_is_not_at_start() {
    assert!(!at("please /sk").unwrap().at_start);
}

#[test]
fn paths_are_not_commands() {
    assert!(at("/usr/bin").is_none());
    assert!(at("see a/b").is_none());
}

#[test]
fn a_caret_before_a_later_slash_is_a_path() {
    assert!(find_trigger("/usr/bin", 4, false).is_none());
}

#[test]
fn an_at_sign_opens_a_mention_and_spaces_stay_in_it() {
    let found = at("read @src/ma").unwrap();

    assert_eq!(found.kind, TriggerKind::Mention);
    assert_eq!((found.query.as_str(), found.start), ("src/ma", 5));
    assert_eq!(at("(@src").unwrap().query, "src");
    assert_eq!(at("see @\"my dir/a b").unwrap().query, "my dir/a b");
}

#[test]
fn an_email_is_not_a_mention() {
    assert!(at("me@host").is_none());
}

#[test]
fn a_pick_replaces_the_whole_token_after_the_caret() {
    let found = find_trigger("@sr/main.rs tail", 3, false).unwrap();

    assert_eq!((found.start, found.end), (0, 11));
}

#[test]
fn code_and_composing_text_never_trigger() {
    assert!(at("`/re").is_none());
    assert!(at("```\n/re").is_none());
    assert!(find_trigger("/re", 3, true).is_none());
    assert!(at("`a` /re").is_some());
}

#[test]
fn offsets_count_utf16_units() {
    let found = at("\u{1F600} @a").unwrap();

    assert_eq!(found.start, 3);
    assert_eq!(found.end, 5);
}

#[test]
fn carets_anywhere_never_panic() {
    for text in ["/review", "@src/a", "@\"my dir/", "", "a @b /c", "é/é@😀x"] {
        let len = u32::try_from(text.encode_utf16().count()).unwrap();

        for caret in 0..=len + 3 {
            let _ = find_trigger(text, caret, false);
        }
    }
}

#[test]
fn a_caret_before_the_slash_offers_nothing() {
    assert!(find_trigger("/review", 0, false).is_none());
    assert!(find_trigger("go /review", 3, false).is_none());
}
