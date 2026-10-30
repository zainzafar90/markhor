use markhor_contract::adapter::AdapterEvent;
use markhor_contract::ids::NativeSessionId;

use super::*;
use crate::wire::parse_frame;

fn feed(normalizer: &mut Normalizer, lines: &[&str]) -> Vec<AdapterEvent> {
    lines
        .iter()
        .filter_map(|line| parse_frame(line))
        .flat_map(|frame| normalizer.frame(frame))
        .collect()
}

const INIT: &str = r#"{"type":"system","subtype":"init","session_id":"s1","model":"Auto"}"#;
const SAID: &str =
    r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Hi"}]},"session_id":"s1"}"#;
const START: &str = r#"{"type":"tool_call","subtype":"started","call_id":"c1","tool_call":{"readToolCall":{"args":{"path":"a"}}},"session_id":"s1"}"#;
const DONE: &str = r#"{"type":"tool_call","subtype":"completed","call_id":"c1","tool_call":{"readToolCall":{"args":{"path":"a"},"result":{"success":{"content":"x"}}}},"session_id":"s1"}"#;
const RESULT: &str =
    r#"{"type":"result","subtype":"success","is_error":false,"result":"Hi","session_id":"s1"}"#;

#[test]
fn a_turn_starts_once_streams_and_pairs_tool_calls() {
    let mut normalizer = Normalizer::default();
    let events = feed(&mut normalizer, &[INIT, SAID, START, START, DONE, RESULT]);

    assert_eq!(
        events,
        [
            AdapterEvent::SessionStarted {
                native_session_id: NativeSessionId("s1".into()),
                model: "Auto".into()
            },
            AdapterEvent::TextDelta("Hi".into()),
            AdapterEvent::ToolCall {
                tool_id: "c1".into(),
                name: "read".into(),
                input: r#"{"path":"a"}"#.into()
            },
            AdapterEvent::ToolResult {
                tool_id: "c1".into(),
                is_error: false,
                output: "x".into()
            },
        ]
    );
    assert!(normalizer.open_tools.is_empty());
    assert_eq!(normalizer.result.map(|r| r.is_error), Some(false));
}

#[test]
fn a_result_after_no_stream_shows_its_text_once() {
    let mut normalizer = Normalizer::default();
    let events = feed(&mut normalizer, &[INIT, RESULT]);

    assert_eq!(events[1], AdapterEvent::TextDelta("Hi".into()));
    assert!(normalizer.saw_output);
}

#[test]
fn a_failed_result_adds_no_text_and_a_result_alone_still_names_the_session() {
    let mut normalizer = Normalizer::default();
    let failed =
        r#"{"type":"result","subtype":"error","is_error":true,"result":"boom","session_id":"s9"}"#;
    let events = feed(&mut normalizer, &[failed]);

    assert!(matches!(events[..], [AdapterEvent::SessionStarted { .. }]));
    assert!(!normalizer.saw_output);
}

#[test]
fn a_result_without_a_start_still_pairs_the_call() {
    let mut normalizer = Normalizer::default();
    let events = feed(&mut normalizer, &[DONE]);

    assert!(matches!(events[1], AdapterEvent::ToolCall { .. }));
    assert!(matches!(events[2], AdapterEvent::ToolResult { .. }));
}
