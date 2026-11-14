use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::ids::NativeSessionId;
use markhor_contract::run_end::RunNotice;
use markhor_contract::tool_facts::tool_facts;

use crate::normalize::{Normalized, Normalizer, Stop};
use crate::wire::parse_frame;

const SESSION: &str = "0190f0a0-0000-7000-8000-000000000001";

fn feed(normalizer: &mut Normalizer, line: &str) -> Normalized {
    normalizer.frame(parse_frame(line).unwrap(), false)
}

fn normalizer() -> Normalizer {
    Normalizer::new(&NativeSessionId(SESSION.into()))
}

#[test]
fn unstreamed_assistant_text_is_emitted_once() {
    let mut normalizer = normalizer();

    let out = feed(
        &mut normalizer,
        r#"{"type":"assistant","message":{"id":"m1","content":[{"type":"text","text":"API Error"}]}}"#,
    );

    assert_eq!(
        out.events,
        vec![AdapterEvent::TextDelta("API Error".into())]
    );
}

#[test]
fn streamed_assistant_text_is_not_repeated() {
    let mut normalizer = normalizer();

    feed(
        &mut normalizer,
        r#"{"type":"stream_event","event":{"type":"message_start","message":{"id":"m1"}}}"#,
    );

    let out = feed(
        &mut normalizer,
        r#"{"type":"assistant","message":{"id":"m1","content":[{"type":"text","text":"Hi"}]}}"#,
    );

    assert!(out.events.is_empty());
}

#[test]
fn subagent_frames_stay_out_of_the_turn() {
    let mut normalizer = normalizer();

    let delta = feed(
        &mut normalizer,
        r#"{"type":"stream_event","parent_tool_use_id":"t1","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"sub"}}}"#,
    );
    let call = feed(
        &mut normalizer,
        r#"{"type":"assistant","parent_tool_use_id":"t1","message":{"content":[{"type":"tool_use","id":"x","name":"Bash","input":{}}]}}"#,
    );

    assert!(delta.events.is_empty());
    assert!(call.events.is_empty());
}

#[test]
fn duplicate_init_is_ignored() {
    let mut normalizer = normalizer();
    let init =
        format!(r#"{{"type":"system","subtype":"init","model":"m","session_id":"{SESSION}"}}"#);

    assert_eq!(feed(&mut normalizer, &init).events.len(), 2);
    assert!(feed(&mut normalizer, &init).events.is_empty());
}

#[test]
fn result_after_interrupt_is_interrupted() {
    let mut normalizer = normalizer();

    let frame = parse_frame(r#"{"type":"result","subtype":"error_during_execution","errors":[]}"#);
    let out = normalizer.frame(frame.unwrap(), true);

    assert!(matches!(
        out.stop,
        Some(Stop::Result(end)) if end.status == TurnEndStatus::Interrupted
    ));
}

#[test]
fn tool_result_array_content_joins_text() {
    let mut normalizer = normalizer();

    let out = feed(
        &mut normalizer,
        r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t1","is_error":true,"content":[{"type":"text","text":"a"},{"type":"text","text":"b"}]}]}}"#,
    );

    assert_eq!(
        out.events,
        vec![AdapterEvent::ToolResult {
            tool_id: "t1".into(),
            is_error: true,
            output: "a\nb".into(),
        }]
    );
}

#[test]
fn bash_description_and_background_survive_into_tool_facts() {
    let mut normalizer = normalizer();
    let out = feed(
        &mut normalizer,
        r#"{"type":"assistant","message":{"id":"m2","content":[{"type":"tool_use","id":"b1","name":"Bash","input":{"command":"pnpm dev","description":"Start the dev server","run_in_background":true}},{"type":"tool_use","id":"s1","name":"TaskStop","input":{"task_id":"bg1"}}]}}"#,
    );
    let facts: Vec<_> = out
        .events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::ToolCall { name, input, .. } => Some(tool_facts(name, input)),
            _ => None,
        })
        .collect();

    assert_eq!(
        facts[0].description.as_deref(),
        Some("Start the dev server")
    );
    assert!(facts[0].background);
    assert_eq!(facts[1].stops.as_deref(), Some("bg1"));
}

#[test]
fn an_api_retry_becomes_a_quiet_notice() {
    let mut normalizer = normalizer();

    let out = feed(
        &mut normalizer,
        r#"{"type":"system","subtype":"api_retry","attempt":2,"max_retries":10,"retry_delay_ms":1000}"#,
    );

    assert_eq!(
        out.events,
        vec![AdapterEvent::Notice(RunNotice::retrying(
            "Retrying the request, attempt 2 of 10"
        ))]
    );
}

#[test]
fn an_api_retry_without_counts_still_says_retrying() {
    let mut normalizer = normalizer();

    let out = feed(
        &mut normalizer,
        r#"{"type":"system","subtype":"api_retry"}"#,
    );

    assert_eq!(
        out.events,
        vec![AdapterEvent::Notice(RunNotice::retrying(
            "Retrying the request"
        ))]
    );
}
