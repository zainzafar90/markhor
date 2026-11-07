use super::*;

fn ask(kind: &str, options: &[(&str, &str)]) -> Ask {
    let options: Vec<Value> = options
        .iter()
        .map(|(id, kind)| json!({ "optionId": id, "name": id, "kind": kind }))
        .collect();

    parse_ask(&json!({
        "sessionId": "s1",
        "toolCall": { "toolCallId": "t", "kind": kind, "title": "Run rm -rf build", "rawInput": { "command": "rm -rf build" } },
        "options": options,
    }))
}

const BOTH: [(&str, &str); 4] = [
    ("a-always", "allow_always"),
    ("a-once", "allow_once"),
    ("r-once", "reject_once"),
    ("r-always", "reject_always"),
];

#[test]
fn allow_picks_allow_once_before_always_so_a_grant_is_never_widened() {
    let ask = ask("execute", &BOTH);

    assert_eq!(
        allow_option(&ask.options).map(|o| o.id.as_str()),
        Some("a-once")
    );
    assert_eq!(
        reject_option(&ask.options).map(|o| o.id.as_str()),
        Some("r-once")
    );
}

#[test]
fn remember_is_the_allow_always_option_and_absent_without_one() {
    let with = ask("execute", &BOTH);
    let without = ask("execute", &[("a-once", "allow_once"), ("r", "reject_once")]);

    assert_eq!(
        remember_option(&with.options).map(|o| o.id.as_str()),
        Some("a-always")
    );
    assert_eq!(remember_option(&without.options), None);
}

#[test]
fn a_request_with_only_reject_options_never_auto_answers_in_any_mode() {
    let ask = ask("edit", &[("r1", "reject_once"), ("r2", "reject_always")]);

    for mode in PermissionMode::ALL {
        assert_eq!(auto_answer(mode, &ask), None, "{mode:?}");
    }
}

#[test]
fn an_option_of_an_unknown_kind_is_dropped_never_taken_for_an_allow() {
    let ask = ask("execute", &[("x", "approve_forever"), ("y", "reject_once")]);

    assert_eq!(ask.options.len(), 1);
    assert_eq!(auto_answer(PermissionMode::FullAccess, &ask), None);
}

#[test]
fn ask_mode_never_auto_answers() {
    assert_eq!(auto_answer(PermissionMode::Ask, &ask("edit", &BOTH)), None);
}

#[test]
fn accept_edits_answers_edits_only_and_asks_for_commands() {
    assert!(auto_answer(PermissionMode::AutoAcceptEdits, &ask("edit", &BOTH)).is_some());
    assert!(auto_answer(PermissionMode::AutoAcceptEdits, &ask("delete", &BOTH)).is_some());
    assert_eq!(
        auto_answer(PermissionMode::AutoAcceptEdits, &ask("execute", &BOTH)),
        None
    );
}

#[test]
fn full_access_answers_with_an_allow_kind() {
    let asked = ask("execute", &BOTH);
    let chosen = auto_answer(PermissionMode::FullAccess, &asked);

    assert_eq!(chosen.map(|o| o.id.as_str()), Some("a-once"));
}

#[test]
fn the_card_lists_the_offered_kinds_in_markhors_words_and_drops_control_characters() {
    let mut forged = ask("execute", &BOTH);
    forged.summary = summary_of(&json!({ "title": "go\x1b[2J now" }), "", &forged.options);

    assert!(!forged.summary.contains('\x1b'));
    assert!(
        forged
            .summary
            .ends_with("Agent options: always allow, allow once, reject, always reject")
    );
}

#[test]
fn answers_use_the_wire_outcome_shapes() {
    let ask = ask("execute", &BOTH);
    let option = allow_option(&ask.options)
        .cloned()
        .unwrap_or_else(|| panic!("no option"));

    assert_eq!(
        selected(&option),
        json!({ "outcome": { "outcome": "selected", "optionId": "a-once" } })
    );
    assert_eq!(
        cancelled(),
        json!({ "outcome": { "outcome": "cancelled" } })
    );
}
