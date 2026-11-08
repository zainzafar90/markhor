use markhor_contract::reconcile::{ReconcileOutcome, Reconciled};
use serde_json::{Value, json};

use super::judge;

const SINCE: f64 = 1_000.0;

fn user(text: &str, at: f64) -> Value {
    json!({"type": "user", "id": "msg_u", "text": text, "time": {"created": at}})
}

fn assistant(text: &str, finish: &str) -> Value {
    json!({
        "type": "assistant",
        "id": "msg_a",
        "time": {"created": 2_000, "completed": 2_100},
        "finish": finish,
        "content": [{"type": "text", "text": text}],
    })
}

fn outcome(messages: &[Value]) -> ReconcileOutcome {
    judge(messages, "go", SINCE, "").outcome()
}

#[test]
fn prompts_before_the_window_do_not_count() {
    assert_eq!(
        outcome(&[user("go", 999.0), assistant("old", "stop")]),
        ReconcileOutcome::NotStarted
    );
    assert_eq!(
        outcome(&[user("go", 999.0), user("go", 1_000.0)]),
        ReconcileOutcome::Unknown
    );
}

#[test]
fn a_slash_text_that_is_not_in_history_may_be_an_expanded_command() {
    let history = [user("Reply with exactly: HELLO WORLD", 1_500.0)];

    assert_eq!(
        judge(&history, "/hello WORLD", SINCE, "").outcome(),
        ReconcileOutcome::Unknown
    );
    assert_eq!(
        judge(&[], "/compact", SINCE, "").outcome(),
        ReconcileOutcome::NotStarted
    );
}

#[test]
fn a_tool_step_or_a_later_prompt_is_not_an_end() {
    assert_eq!(
        outcome(&[user("go", 1_500.0), assistant("", "tool-calls")]),
        ReconcileOutcome::Unknown
    );
    assert_eq!(
        outcome(&[
            user("go", 1_500.0),
            assistant("a", "stop"),
            user("next", 3e3)
        ]),
        ReconcileOutcome::Unknown
    );
}

#[test]
fn an_untimed_matching_prompt_is_unknown() {
    let untimed = json!({"type": "user", "id": "msg_u", "text": "go", "time": {}});

    assert_eq!(outcome(&[untimed]), ReconcileOutcome::Unknown);
}

#[test]
fn a_failed_idle_names_its_error() {
    let idle = json!({
        "type": "idle", "id": "msg_i", "time": {"created": 3_000},
        "outcome": "failed", "error": {"type": "provider.auth", "message": "Bad key"},
    });

    assert_eq!(
        judge(&[user("go", 1_500.0), idle], "go", SINCE, ""),
        Reconciled::Interrupted {
            evidence: "OpenCode reports the turn failed: Bad key".to_owned(),
            text: None,
        }
    );
}

#[test]
fn completed_text_is_capped_at_a_char_boundary() {
    let long = "é".repeat(40_000);
    let verdict = judge(
        &[user("go", 1_500.0), assistant(&long, "stop")],
        "go",
        SINCE,
        "",
    );

    let Reconciled::Completed {
        text: Some(text), ..
    } = verdict
    else {
        panic!("expected completed text: {verdict:?}");
    };

    assert_eq!(text.len(), 64 * 1024);
    assert!(long.starts_with(&text));
}
