use serde_json::{Value, json};
use zenro_contract::adapter::AdapterEvent;

use crate::ending::RunStop;
use crate::normalize::Normalizer;

fn delta(kind: &str, text: &str) -> Value {
    json!({ "type": "message_update", "assistantMessageEvent": {
        "type": kind, "contentIndex": 0, "delta": text,
    } })
}

fn end(stop: &str, content: Value) -> Value {
    json!({ "type": "message_end", "message": {
        "role": "assistant", "stopReason": stop, "errorMessage": "overloaded",
        "content": content, "model": "m",
    } })
}

fn feed(normalizer: &mut Normalizer, frame: &Value) -> Vec<AdapterEvent> {
    normalizer.event(frame["type"].as_str().unwrap(), frame)
}

#[test]
fn the_final_message_adds_only_what_streaming_missed() {
    let mut normalizer = Normalizer::default();

    feed(&mut normalizer, &delta("text_delta", "hel"));

    let events = feed(
        &mut normalizer,
        &end("stop", json!([{ "type": "text", "text": "hello" }])),
    );

    assert_eq!(events, [AdapterEvent::TextDelta("lo".into())]);
    assert_eq!(normalizer.stop, RunStop::default());
}

#[test]
fn reasoning_streams_apart_from_text() {
    let mut normalizer = Normalizer::default();
    let events = feed(&mut normalizer, &delta("thinking_delta", "hmm"));

    assert_eq!(events, [AdapterEvent::ReasoningDelta("hmm".into())]);
    assert!(feed(&mut normalizer, &delta("toolcall_delta", "{")).is_empty());
}

#[test]
fn a_retried_error_clears_once_a_later_message_succeeds() {
    let mut normalizer = Normalizer::default();

    feed(&mut normalizer, &end("error", json!([])));

    assert_eq!(normalizer.stop.error.as_deref(), Some("overloaded"));

    feed(&mut normalizer, &end("stop", json!([])));

    assert_eq!(normalizer.stop.error, None);

    feed(&mut normalizer, &end("aborted", json!([])));

    assert!(normalizer.stop.aborted);
}

#[test]
fn tools_report_one_call_and_their_text_result() {
    let mut normalizer = Normalizer::default();
    let start = json!({
        "type": "tool_execution_start", "toolCallId": "t1", "toolName": "bash",
        "args": { "command": "ls" },
    });
    let finish = json!({
        "type": "tool_execution_end", "toolCallId": "t1", "toolName": "bash", "isError": false,
        "result": { "content": [{ "type": "text", "text": "a" }, { "type": "text", "text": "b" }] },
    });

    assert_eq!(
        feed(&mut normalizer, &start),
        [AdapterEvent::ToolCall {
            tool_id: "t1".into(),
            name: "bash".into(),
            input: r#"{"command":"ls"}"#.into(),
        }]
    );
    assert!(feed(&mut normalizer, &start).is_empty());
    assert_eq!(
        feed(&mut normalizer, &finish),
        [AdapterEvent::ToolResult {
            tool_id: "t1".into(),
            is_error: false,
            output: "a\nb".into(),
        }]
    );
}

#[test]
fn a_final_retry_failure_fails_the_run() {
    let mut normalizer = Normalizer::default();
    let gave_up = json!({ "type": "auto_retry_end", "success": false, "finalError": "529" });

    feed(&mut normalizer, &gave_up);

    assert_eq!(normalizer.stop.error.as_deref(), Some("529"));
}
