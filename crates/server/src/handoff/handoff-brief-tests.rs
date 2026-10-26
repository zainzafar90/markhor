use super::*;

const HEADER: &str = "Earlier conversation.";

fn turn(user: &str, answer: Option<&str>) -> TurnText {
    TurnText {
        user: format!("User:\n{user}"),
        answer: answer.map(|text| format!("Assistant:\n{text}")),
    }
}

fn numbered(count: usize, filler: usize) -> Vec<TurnText> {
    (0..count)
        .map(|index| {
            let text = format!("{index} {}", "x".repeat(filler));

            turn(&text, Some(&text))
        })
        .collect()
}

fn brief(built: Built) -> Brief {
    match built {
        Built::Brief(brief) => brief,
        other => panic!("expected a brief, got {other:?}"),
    }
}

#[test]
fn no_turns_means_nothing_to_hand_over() {
    assert_eq!(build_brief(HEADER, &[], None, 16_000), Built::Nothing);
}

#[test]
fn a_small_chat_is_handed_over_whole_in_order() {
    let turns = vec![turn("one", Some("a")), turn("two", Some("b"))];
    let done = brief(build_brief(HEADER, &turns, None, 16_000));

    assert_eq!(
        done.text,
        "Earlier conversation.\n\nUser:\none\n\nAssistant:\na\n\nUser:\ntwo\n\nAssistant:\nb"
    );
    assert_eq!(done.omitted_turns, 0);
}

#[test]
fn the_first_message_and_the_latest_message_and_answer_survive_a_tight_budget() {
    let turns = numbered(40, 400);
    let done = brief(build_brief(HEADER, &turns, None, 700));

    assert!(done.text.contains("User:\n0 xxx"));
    assert!(done.text.contains("User:\n39 xxx"));
    assert!(done.text.contains("Assistant:\n39 xxx"));
    assert!(!done.text.contains("User:\n20 xxx"));
    assert!(done.omitted_turns > 0);
}

#[test]
fn older_turns_are_added_newest_first_and_dropped_whole() {
    let turns = numbered(40, 400);
    let done = brief(build_brief(HEADER, &turns, None, 1_200));
    let kept: Vec<usize> = (1..39)
        .filter(|index| done.text.contains(&format!("User:\n{index} xxx")))
        .collect();

    assert!(!kept.is_empty());
    assert_eq!(kept.last().copied(), Some(38));
    assert!(kept.windows(2).all(|pair| pair[1] == pair[0] + 1));

    for index in &kept {
        assert!(done.text.contains(&format!("Assistant:\n{index} xxx")));
    }
}

#[test]
fn the_brief_never_goes_over_the_token_budget() {
    for budget in [200, 700, 1_200, 4_000] {
        let turns = numbered(60, 333);

        if let Built::Brief(done) = build_brief(HEADER, &turns, Some("To-do list:\n- x"), budget) {
            assert!(done.tokens <= budget, "{} > {budget}", done.tokens);
            assert!(done.text.len() <= budget as usize * BYTES_PER_TOKEN);
        }
    }
}

#[test]
fn an_answer_that_does_not_fit_is_dropped_whole_not_cut() {
    let turns = vec![
        turn("do it", Some(&"y".repeat(5_000))),
        turn("again", Some(&"z".repeat(5_000))),
    ];
    let done = brief(build_brief(HEADER, &turns, None, 100));

    assert!(!done.text.contains('y'));
    assert!(!done.text.contains('z'));
    assert!(done.text.contains("User:\ndo it"));
    assert!(done.text.contains("User:\nagain"));
}

#[test]
fn a_last_message_too_long_to_fit_refuses() {
    let turns = vec![turn("first", None), turn(&"w".repeat(10_000), None)];

    assert_eq!(build_brief(HEADER, &turns, None, 500), Built::TooLong);
}

#[test]
fn a_first_message_too_long_to_fit_refuses() {
    let turns = vec![turn(&"w".repeat(10_000), None), turn("last", None)];

    assert_eq!(build_brief(HEADER, &turns, None, 500), Built::TooLong);
}

#[test]
fn leaving_turns_out_is_said_in_the_header() {
    let turns = numbered(40, 400);
    let cut = brief(build_brief(HEADER, &turns, None, 700));
    let whole = brief(build_brief(HEADER, &numbered(2, 4), None, 700));

    assert!(
        cut.text
            .starts_with("Earlier conversation. Some older turns are left out.")
    );
    assert!(!whole.text.contains("left out"));
}

#[test]
fn the_to_do_list_is_kept_before_older_turns_when_the_budget_is_tight() {
    let turns = numbered(40, 400);
    let tight = brief(build_brief(
        HEADER,
        &turns,
        Some("To-do list:\n- ship"),
        300,
    ));

    assert!(tight.text.contains("To-do list:\n- ship"));
    assert!(tight.text.contains("User:\n39 xxx"));
    assert!(!tight.text.contains("User:\n38 xxx"));
}

#[test]
fn the_window_caps_the_budget_to_a_quarter() {
    assert_eq!(budget_tokens(None), 16_000);
    assert_eq!(budget_tokens(Some(200_000)), 16_000);
    assert_eq!(budget_tokens(Some(32_000)), 8_000);
    assert_eq!(budget_tokens(Some(0)), 0);
}

#[test]
fn tokens_are_one_per_four_bytes_rounded_up() {
    assert_eq!(tokens_of(""), 0);
    assert_eq!(tokens_of("abcd"), 1);
    assert_eq!(tokens_of("abcde"), 2);
}
