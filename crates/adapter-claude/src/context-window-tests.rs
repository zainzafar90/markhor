use markhor_contract::adapter::AdapterEvent;
use markhor_contract::context_window::{CompactTrigger, Compaction, ContextFill};
use markhor_contract::ids::NativeSessionId;

use crate::normalize::Normalizer;
use crate::wire::parse_frame;

const SESSION: &str = "0190f0a0-0000-7000-8000-000000000001";

fn events(lines: &[&str]) -> Vec<AdapterEvent> {
    let mut normalizer = Normalizer::new(&NativeSessionId(SESSION.into()));

    lines
        .iter()
        .flat_map(|line| normalizer.frame(parse_frame(line).unwrap(), false).events)
        .collect()
}

fn init(model: &str) -> String {
    format!(r#"{{"type":"system","subtype":"init","model":"{model}","session_id":"{SESSION}"}}"#)
}

const CALL: &str = r#"{"type":"assistant","message":{"id":"m1","content":[],"usage":{"input_tokens":18,"cache_creation_input_tokens":3719,"cache_read_input_tokens":49648,"output_tokens":12}}}"#;

fn context(events: &[AdapterEvent]) -> Option<ContextFill> {
    events.iter().find_map(|event| match event {
        AdapterEvent::Context(fill) => Some(*fill),
        _ => None,
    })
}

#[test]
fn fill_is_the_last_main_call_and_window_its_model_entry() {
    let result = r#"{"type":"result","subtype":"success","modelUsage":{"claude-haiku-4-5":{"contextWindow":200000},"claude-opus-4-7":{"contextWindow":1000000}}}"#;
    let seen = events(&[&init("claude-opus-4-7"), CALL, result]);

    assert_eq!(
        context(&seen),
        Some(ContextFill {
            used_tokens: 53_397,
            window_tokens: Some(1_000_000),
        })
    );
}

#[test]
fn an_unmatched_model_among_many_leaves_the_window_unknown() {
    let result = r#"{"type":"result","subtype":"success","modelUsage":{"a":{"contextWindow":200000},"b":{"contextWindow":0}}}"#;
    let seen = events(&[&init("claude-opus-4-7"), CALL, result]);

    assert_eq!(context(&seen).unwrap().window_tokens, None);
}

#[test]
fn a_compacting_status_in_a_normal_turn_is_automatic() {
    let status = r#"{"type":"system","subtype":"status","status":"compacting"}"#;
    let seen = events(&[&init("m"), CALL, status]);

    assert_eq!(
        seen.last(),
        Some(&AdapterEvent::Compacting(CompactTrigger::Auto))
    );
}

#[test]
fn a_compact_command_turn_is_manual_and_a_null_status_says_nothing() {
    let status = r#"{"type":"system","subtype":"status","status":"compacting"}"#;
    let idle = r#"{"type":"system","subtype":"status","status":null}"#;
    let mut normalizer =
        Normalizer::new(&NativeSessionId(SESSION.into())).compact_trigger(CompactTrigger::Manual);
    let started = normalizer.frame(parse_frame(status).unwrap(), false).events;
    let ended = normalizer.frame(parse_frame(idle).unwrap(), false).events;

    assert_eq!(
        started,
        vec![AdapterEvent::Compacting(CompactTrigger::Manual)]
    );
    assert!(ended.is_empty());
}

#[test]
fn sub_agent_calls_never_set_the_fill() {
    let child = r#"{"type":"assistant","parent_tool_use_id":"t1","message":{"content":[],"usage":{"input_tokens":900000,"output_tokens":1}}}"#;
    let result = r#"{"type":"result","subtype":"success"}"#;
    let seen = events(&[&init("m"), CALL, child, result]);

    assert_eq!(context(&seen).unwrap().used_tokens, 53_397);
}

#[test]
fn a_compact_boundary_reports_both_counts_and_clears_the_old_fill() {
    let boundary = r#"{"type":"system","subtype":"compact_boundary","compact_metadata":{"trigger":"auto","pre_tokens":180000,"post_tokens":9000}}"#;
    let result = r#"{"type":"result","subtype":"success"}"#;
    let seen = events(&[&init("m"), CALL, boundary, result]);

    assert!(seen.contains(&AdapterEvent::Compacted(Compaction {
        before_tokens: Some(180_000),
        after_tokens: Some(9_000),
    })));
    assert_eq!(context(&seen), None, "no call since the boundary");
}

#[test]
fn a_boundary_without_metadata_still_marks_a_compaction() {
    let seen = events(&[r#"{"type":"system","subtype":"compact_boundary"}"#]);

    assert_eq!(
        seen,
        vec![AdapterEvent::Compacted(Compaction {
            before_tokens: None,
            after_tokens: None,
        })]
    );
}
