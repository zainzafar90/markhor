use super::*;
use crate::wire::{Frame, parse_frame};

fn end(line: &str, code: Option<&str>) -> TurnEnd {
    let Ok(Frame::Result(result)) = parse_frame(line) else {
        panic!("not a result: {line}");
    };

    let signals = Signals {
        assistant_code: code,
        rejected_reset: None,
    };

    result_end(&result, &signals)
}

#[test]
fn native_failure_signals_map_to_their_reason() {
    let cases = [
        (
            r#"{"type":"result","subtype":"success","is_error":true}"#,
            Some("authentication_failed"),
            EndReason::SignedOut,
        ),
        (
            r#"{"type":"result","subtype":"success","api_error_status":401,"is_error":true}"#,
            None,
            EndReason::SignedOut,
        ),
        (
            r#"{"type":"result","subtype":"success","is_error":true}"#,
            Some("overloaded"),
            EndReason::Overloaded,
        ),
        (
            r#"{"type":"result","subtype":"success","terminal_reason":"blocking_limit"}"#,
            None,
            EndReason::ContextFull,
        ),
        (
            r#"{"type":"result","subtype":"success","api_error_status":429}"#,
            None,
            EndReason::UsageLimit,
        ),
    ];

    for (line, code, reason) in cases {
        let end = end(line, code);

        assert_eq!(end.status, TurnEndStatus::Failed, "{line}");
        assert_eq!(end.reason, Some(reason), "{line}");
    }
}

#[test]
fn a_reset_in_the_old_result_text_is_named() {
    let end = end(
        r#"{"type":"result","subtype":"success","is_error":true,"result":"Claude AI usage limit reached|1792843200"}"#,
        Some("rate_limit"),
    );

    assert_eq!(
        end.error.as_deref(),
        Some("Claude usage limit reached. It resets at 2026-10-24T12:00:00Z.")
    );
}

#[test]
fn a_plain_success_stays_completed_without_a_reason() {
    let end = end(
        r#"{"type":"result","subtype":"success","is_error":false,"terminal_reason":"completed"}"#,
        None,
    );

    assert_eq!(end, TurnEnd::new(TurnEndStatus::Completed, None));
}

#[test]
fn a_failed_compact_inside_a_success_result_fails_the_turn() {
    let end = end(
        r#"{"type":"result","subtype":"success","is_error":false,"compact_result":"failed"}"#,
        None,
    );

    assert_eq!(end.status, TurnEndStatus::Failed);
    assert_eq!(
        end.error.as_deref(),
        Some("Claude could not compact the conversation.")
    );
}

#[test]
fn a_finished_compact_stays_completed() {
    let end = end(
        r#"{"type":"result","subtype":"success","compact_result":"success"}"#,
        None,
    );

    assert_eq!(end, TurnEnd::new(TurnEndStatus::Completed, None));
}
