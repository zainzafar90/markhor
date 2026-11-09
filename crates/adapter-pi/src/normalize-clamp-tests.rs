use markhor_contract::adapter::AdapterEvent;
use serde_json::{Value, json};

use crate::normalize::{Normalizer, THINKING_CAP};

fn thinking(delta: &str) -> Value {
    json!({ "type": "message_update", "assistantMessageEvent": {
        "type": "thinking_delta", "contentIndex": 0, "delta": delta,
    } })
}

fn end(thought: &str) -> Value {
    json!({ "type": "message_end", "message": {
        "role": "assistant", "stopReason": "stop", "model": "m",
        "content": [{ "type": "thinking", "thinking": thought }],
    } })
}

fn feed(normalizer: &mut Normalizer, frame: &Value) -> Vec<AdapterEvent> {
    normalizer.event(frame["type"].as_str().unwrap(), frame)
}

fn reasoning_bytes(events: &[AdapterEvent]) -> usize {
    events
        .iter()
        .map(|event| match event {
            AdapterEvent::ReasoningDelta(text) => text.len(),
            _ => 0,
        })
        .sum()
}

#[test]
fn streamed_thinking_stops_at_the_cap_for_each_block() {
    let mut normalizer = Normalizer::default();
    let chunk = "x".repeat(THINKING_CAP / 2 + 1);
    let mut sent = 0;

    for _ in 0..4 {
        sent += reasoning_bytes(&feed(&mut normalizer, &thinking(&chunk)));
    }

    assert_eq!(sent, THINKING_CAP);
}

#[test]
fn the_final_message_cannot_add_thinking_past_the_cap() {
    let mut normalizer = Normalizer::default();
    let long = "y".repeat(THINKING_CAP * 2);

    let events = feed(&mut normalizer, &end(&long));

    assert_eq!(reasoning_bytes(&events), THINKING_CAP);
    assert!(feed(&mut normalizer, &end(&long)).is_empty());
}

#[test]
fn a_cut_never_splits_a_character() {
    let mut normalizer = Normalizer::default();
    let long = "é".repeat(THINKING_CAP);
    let events = feed(&mut normalizer, &thinking(&long));

    assert!(reasoning_bytes(&events) <= THINKING_CAP);
    assert!(
        events
            .iter()
            .all(|event| matches!(event, AdapterEvent::ReasoningDelta(text) if !text.is_empty()))
    );
}
