use super::*;

fn row(body: RowBody) -> ChatRow {
    ChatRow {
        key: "k".into(),
        revision: 1,
        body,
    }
}

fn user(state: SendState) -> ChatRow {
    row(RowBody::User {
        text: "go".into(),
        attachments: Vec::new(),
        state,
        command_id: Some("cmd-1".into()),
        sent_at: None,
        recovery: Vec::new(),
        agent: None,
    })
}

fn thought(text: &str) -> ChatRow {
    row(RowBody::Reasoning {
        summary: "x".into(),
        text: text.into(),
    })
}

fn said() -> ChatRow {
    row(RowBody::Notice { text: "x".into() })
}

fn word(turn: &str) -> WaitState {
    WaitState::Word { turn: turn.into() }
}

#[test]
fn a_running_turn_with_nothing_yet_shows_a_word() {
    assert_eq!(wait_state(&[user(SendState::Sent)], true), word("cmd-1"));
}

#[test]
fn text_or_a_step_as_the_latest_row_shows_a_word_again() {
    assert_eq!(
        wait_state(&[user(SendState::Sent), said()], true),
        word("cmd-1")
    );
}

#[test]
fn a_thought_as_the_latest_row_shows_thinking_with_its_size() {
    assert_eq!(
        wait_state(&[user(SendState::Sent), thought("abc")], true),
        WaitState::Thinking {
            turn: "cmd-1".into(),
            size: 3
        }
    );
}

#[test]
fn nothing_shows_when_the_turn_is_not_running() {
    assert_eq!(wait_state(&[user(SendState::Sent)], false), WaitState::None);
    assert_eq!(wait_state(&[], true), WaitState::None);
}

#[test]
fn unaccepted_and_queued_messages_show_queued() {
    for state in [SendState::Sending, SendState::Queued] {
        assert_eq!(wait_state(&[user(state)], false), WaitState::Queued);
    }
}

#[test]
fn failed_states_show_nothing() {
    for state in [
        SendState::Failed,
        SendState::Rejected,
        SendState::Cancelled,
        SendState::Interrupted,
        SendState::Unconfirmed,
    ] {
        assert_eq!(wait_state(&[user(state)], true), WaitState::None);
    }
}

#[test]
fn only_the_newest_message_counts() {
    let rows = [user(SendState::Sent), said(), user(SendState::Sent)];

    assert_eq!(wait_state(&rows, true), word("cmd-1"));
}

#[test]
fn the_word_changes_every_2800_ms_in_list_order_and_wraps() {
    let first = wait_word("t".into(), 0, false);
    let at = WORDS
        .iter()
        .position(|each| first == format!("{each}\u{2026}"))
        .unwrap();

    assert_eq!(wait_word("t".into(), 2799, false), first);

    for step in 1..=13 {
        let want = format!("{}\u{2026}", WORDS[(at + step) % WORDS.len()]);

        assert_eq!(wait_word("t".into(), step as u64 * WORD_MS, false), want);
    }
}

#[test]
fn a_turn_always_starts_on_the_same_word_and_turns_differ() {
    assert_eq!(
        wait_word("a".into(), 0, false),
        wait_word("a".into(), 0, false)
    );

    let starts: std::collections::HashSet<String> = (0..40)
        .map(|n| wait_word(format!("turn-{n}"), 0, false))
        .collect();

    assert!(starts.len() > 6);
}

#[test]
fn the_list_has_no_words_from_claudes_own() {
    for banned in [
        "Pondering",
        "Noodling",
        "Musing",
        "Imagining",
        "Deliberating",
    ] {
        assert!(!WORDS.contains(&banned));
    }

    assert!((10..=12).contains(&WORDS.len()));
}

#[test]
fn reduced_motion_keeps_one_word() {
    assert_eq!(wait_word("t".into(), 2800 * 3, true), "Working\u{2026}");
}

#[test]
fn thinking_forms_follow_idle_time() {
    assert_eq!(thinking_line(7, 3, 0), "7s \u{00B7} thinking\u{2026}");
    assert_eq!(thinking_line(7, 3, 1499), "7s \u{00B7} thinking\u{2026}");
    assert_eq!(thinking_line(10, 4, 1500), "10s \u{00B7} thought for 4s");
    assert_eq!(thinking_line(10, 0, 5000), "10s \u{00B7} thought for 1s");
}

#[test]
fn a_steer_keeps_the_running_turns_line() {
    assert_eq!(
        wait_state(&[user(SendState::Steering)], true),
        word("cmd-1")
    );
}
