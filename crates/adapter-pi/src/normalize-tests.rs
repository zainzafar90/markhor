/* ported from T3 Code (MIT): packages/provider-pi/src/server/adapter.test.ts (retry shapes) */
use markhor_contract::adapter::AdapterEvent;
use serde_json::{Value, json};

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
fn a_running_tools_partial_result_is_replace_style_live_output() {
    let mut normalizer = Normalizer::default();
    let update = |text: &str| {
        json!({
            "type": "tool_execution_update", "toolCallId": "t1", "toolName": "bash",
            "partialResult": { "content": [{ "type": "text", "text": text }] },
        })
    };

    assert!(feed(&mut normalizer, &update("early")).is_empty());

    feed(
        &mut normalizer,
        &json!({ "type": "tool_execution_start", "toolCallId": "t1", "toolName": "bash",
                 "args": {} }),
    );

    assert!(feed(&mut normalizer, &update("")).is_empty());
    assert_eq!(
        feed(&mut normalizer, &update("a\nb\n")),
        [AdapterEvent::ToolOutput {
            tool_id: "t1".into(),
            delta: "a\nb\n".into(),
            replace: true,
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

#[test]
fn a_recorded_retry_start_is_quiet_and_a_recovered_retry_leaves_no_error() {
    let mut normalizer = Normalizer::default();
    let start = json!({ "type": "auto_retry_start", "attempt": 1, "maxAttempts": 3,
        "delayMs": 3000, "errorMessage": "529 overloaded" });
    let recovered = json!({ "type": "auto_retry_end", "success": true, "attempt": 1 });

    assert!(feed(&mut normalizer, &start).is_empty());
    feed(&mut normalizer, &recovered);

    assert_eq!(normalizer.stop.error, None);
}

fn usage(input: u64) -> Value {
    json!({ "input": input, "output": 1, "cacheRead": 0, "cacheWrite": 0, "cost": { "total": 0.5 } })
}

#[test]
fn tool_results_and_usage_entries_bill_the_run_once() {
    let mut normalizer = Normalizer::default();
    let reply = json!({ "type": "message_end", "message": {
        "role": "assistant", "stopReason": "toolUse", "content": [],
        "provider": "p", "model": "m", "usage": usage(10),
    } });
    let tool = json!({ "type": "message_end", "message": {
        "role": "toolResult", "toolCallId": "c", "content": [], "usage": usage(7),
    } });
    let quiet_tool = json!({ "type": "message_end", "message": {
        "role": "toolResult", "toolCallId": "d", "content": [],
    } });
    let turn_end = json!({ "type": "turn_end", "toolResults": [tool["message"].clone()] });
    let warmed = json!({ "type": "entry_appended", "entry": {
        "type": "usage", "kind": "cache_warm", "provider": "p", "model": "m", "usage": usage(3),
    } });

    for frame in [&reply, &tool, &quiet_tool, &turn_end, &warmed] {
        feed(&mut normalizer, frame);
    }

    let usage = normalizer.usage.finish(None).unwrap();
    let run = usage.run.unwrap();

    assert_eq!(run.uncached_input_tokens, 20);
    assert_eq!(run.output_tokens, 3);
    assert_eq!(run.reported_cost_usd, Some(1.5));
    assert_eq!(usage.models[0].run.unwrap().uncached_input_tokens, 13);
}
