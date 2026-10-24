use serde_json::{Value, json};
use zenro_contract::adapter::AdapterEvent;
use zenro_contract::usage::Usage;

use crate::bus::Native;
use crate::normalize::Normalizer;
use crate::wire::parse_frame;

fn feed(normalizer: &mut Normalizer, kind: &str, data: Value) -> crate::normalize::Step {
    let frame = parse_frame(&json!({ "type": kind, "data": data })).unwrap();

    normalizer.frame(frame)
}

fn delta(message: &str, text: &str) -> Value {
    json!({"sessionID": "ses_a", "assistantMessageID": message, "ordinal": 0, "delta": text})
}

#[test]
fn other_sessions_are_ignored_and_terminal_needs_a_start() {
    let mut normalizer = Normalizer::new("ses_a");

    let foreign = feed(
        &mut normalizer,
        "session.text.delta",
        json!({"sessionID": "ses_b", "delta": "x"}),
    );
    let early = feed(
        &mut normalizer,
        "session.execution.succeeded",
        json!({"sessionID": "ses_a"}),
    );

    assert!(!foreign.relevant && foreign.events.is_empty());
    assert!(early.relevant && early.end.is_none());

    feed(
        &mut normalizer,
        "session.execution.started",
        json!({"sessionID": "ses_a"}),
    );

    let done = feed(
        &mut normalizer,
        "session.execution.succeeded",
        json!({"sessionID": "ses_a"}),
    );

    assert_eq!(done.end, Some(Native::Succeeded));
}

#[test]
fn usage_sums_steps_once_per_message() {
    let mut normalizer = Normalizer::new("ses_a");
    let step = |message: &str, input: u64| {
        json!({"sessionID": "ses_a", "assistantMessageID": message,
               "tokens": {"input": input, "output": 2, "reasoning": 0, "cache": {"read": 5, "write": 1}}})
    };

    feed(&mut normalizer, "session.step.ended", step("msg_1", 10));
    feed(&mut normalizer, "session.step.ended", step("msg_1", 10));
    feed(&mut normalizer, "session.step.ended", step("msg_2", 7));

    assert_eq!(
        normalizer.total_usage(),
        Some(Usage {
            uncached_input_tokens: 17,
            cache_read_tokens: Some(10),
            cache_write_tokens: Some(2),
            cache_write_5m_tokens: None,
            cache_write_1h_tokens: None,
            output_tokens: 4,
            reported_cost_usd: None,
        })
    );
}

#[test]
fn reconcile_emits_only_what_the_stream_missed() {
    let mut normalizer = Normalizer::new("ses_a");

    feed(&mut normalizer, "session.text.delta", delta("msg_a", "Hel"));
    normalizer.degraded = true;
    feed(&mut normalizer, "session.text.delta", delta("msg_a", "lo"));

    let messages = vec![
        json!({"type": "user", "id": "msg_old", "text": "earlier"}),
        json!({"type": "user", "id": "msg_u", "text": "Say hello"}),
        json!({"type": "assistant", "id": "msg_a", "time": {"created": 1, "completed": 2},
               "tokens": {"input": 3, "output": 4, "reasoning": 0, "cache": {"read": 0, "write": 0}},
               "content": [
                   {"type": "text", "text": "Hello"},
                   {"type": "tool", "id": "call_1", "name": "read", "time": {"created": 1},
                    "state": {"status": "completed", "input": {"path": "/x"},
                              "content": [{"type": "text", "text": "ok"}]}},
                   {"type": "text", "text": " world"}]}),
        json!({"type": "idle", "id": "msg_i", "time": {"created": 3}, "outcome": "succeeded"}),
    ];

    let step = normalizer.reconcile(&messages, "msg_u");
    let again = normalizer.reconcile(&messages, "msg_u");

    assert_eq!(
        step.events,
        vec![
            AdapterEvent::TextDelta("lo world".into()),
            AdapterEvent::ToolCall {
                tool_id: "msg_a:call_1".into(),
                name: "read".into(),
                input: r#"{"path":"/x"}"#.into(),
            },
            AdapterEvent::ToolResult {
                tool_id: "msg_a:call_1".into(),
                is_error: false,
                output: "ok".into(),
            },
        ]
    );
    assert_eq!(step.end, Some(Native::Succeeded));
    assert!(again.events.is_empty());
    assert_eq!(normalizer.total_usage().unwrap().uncached_input_tokens, 3);
    assert!(
        normalizer
            .reconcile(&messages, "msg_missing")
            .events
            .is_empty()
    );
}
