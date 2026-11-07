use markhor_contract::adapter::AdapterEvent;
use markhor_contract::context_window::ContextFill;
use markhor_contract::usage::{TokenCounts, Usage, UsageCompleteness, UsageScope};
use serde_json::{Value, json};

use crate::ending::TurnEnd;
use crate::items::tool_item;
use crate::normalize::Normalizer;

fn events(normalizer: &mut Normalizer, method: &str, params: Value) -> Vec<AdapterEvent> {
    normalizer
        .notification(method, &params, Some("th"), false)
        .events
}

#[test]
fn other_threads_are_ignored() {
    let mut normalizer = Normalizer::default();
    let params = json!({ "threadId": "child", "itemId": "m", "delta": "hi" });

    assert!(events(&mut normalizer, "item/agentMessage/delta", params).is_empty());
}

#[test]
fn command_output_delta_is_live_tool_output() {
    let mut normalizer = Normalizer::default();
    let params = json!({ "threadId": "th", "itemId": "c1", "delta": "line\n" });
    let got = events(&mut normalizer, "item/commandExecution/outputDelta", params);

    assert_eq!(
        got,
        [AdapterEvent::ToolOutput {
            tool_id: "c1".to_owned(),
            delta: "line\n".to_owned(),
            replace: false,
        }]
    );
}

fn breakdown(input: u64, read: u64, write: u64, output: u64) -> Value {
    json!({ "inputTokens": input, "cachedInputTokens": read, "cacheWriteInputTokens": write,
            "outputTokens": output, "reasoningOutputTokens": 0 })
}

fn counts(uncached: u64, read: u64, write: u64, output: u64) -> TokenCounts {
    TokenCounts {
        uncached_input_tokens: uncached,
        cache_read_tokens: Some(read),
        cache_write_tokens: Some(write),
        output_tokens: output,
        ..TokenCounts::default()
    }
}

/* resumed: total already holds earlier turns */
#[test]
fn usage_is_this_turns_share_of_the_running_total() {
    let mut normalizer = Normalizer::default();
    let first = json!({ "tokenUsage": {
        "total": breakdown(1100, 880, 0, 55), "last": breakdown(100, 80, 0, 5) } });
    let second = json!({ "tokenUsage": {
        "total": breakdown(1150, 920, 6, 60), "last": breakdown(50, 40, 6, 5) } });

    for update in [&first, &first, &second] {
        events(&mut normalizer, "thread/tokenUsage/updated", update.clone());
    }

    let done = json!({ "turn": { "id": "t", "status": "completed" } });

    assert_eq!(
        events(&mut normalizer, "turn/completed", done),
        vec![
            AdapterEvent::Usage(Usage {
                scope: UsageScope::SelfOnly,
                completeness: UsageCompleteness::Complete,
                run: Some(counts(24, 120, 6, 10)),
                session: Some(counts(224, 920, 6, 60)),
                models: Vec::new(),
            }),
            AdapterEvent::Context(ContextFill {
                used_tokens: 55,
                window_tokens: None,
            })
        ]
    );
}

#[test]
fn a_child_thread_makes_the_usage_incomplete() {
    let mut normalizer = Normalizer::default();
    let update = json!({ "tokenUsage": {
        "total": breakdown(10, 0, 0, 1), "last": breakdown(10, 0, 0, 1) } });
    let child = json!({ "threadId": "child", "itemId": "m", "delta": "hi" });

    events(&mut normalizer, "thread/tokenUsage/updated", update);
    events(&mut normalizer, "item/agentMessage/delta", child);

    let done = json!({ "turn": { "id": "t", "status": "completed" } });
    let usage = match &events(&mut normalizer, "turn/completed", done)[..] {
        [AdapterEvent::Usage(usage), ..] => usage.clone(),
        other => panic!("no usage: {other:?}"),
    };

    assert_eq!(usage.completeness, UsageCompleteness::ChildrenUnknown);
    assert_eq!(usage.run, Some(counts(10, 0, 0, 1)));
}

#[test]
fn a_failed_turn_ends_with_codex_error() {
    let mut normalizer = Normalizer::default();
    let params = json!({ "turn": { "status": "failed", "error": { "message": "boom" } } });

    let normalized = normalizer.notification("turn/completed", &params, Some("th"), false);

    assert_eq!(normalized.end, Some(TurnEnd::failed("boom")));
    assert!(normalized.events.is_empty(), "no usage was reported");
}

#[test]
fn unstreamed_messages_fall_back_to_their_text_once() {
    let mut normalizer = Normalizer::default();
    let delta = json!({ "itemId": "m1", "delta": "Hi" });
    let streamed = json!({ "item": { "type": "agentMessage", "id": "m1", "text": "Hi" } });
    let silent = json!({ "item": { "type": "agentMessage", "id": "m2", "text": "Tail" } });

    events(&mut normalizer, "item/agentMessage/delta", delta);

    assert!(events(&mut normalizer, "item/completed", streamed).is_empty());
    assert_eq!(
        events(&mut normalizer, "item/completed", silent),
        vec![AdapterEvent::TextDelta("Tail".into())]
    );
}

#[test]
fn a_declined_item_reports_one_result() {
    let mut normalizer = Normalizer::default();
    let item = json!({ "type": "commandExecution", "id": "c1", "command": "rm x" });
    let tool = tool_item(&item).unwrap();

    let declined = normalizer.declined(&tool, "Denied in Markhor.");

    let mut completed = item.clone();
    completed["status"] = json!("declined");

    let later = events(
        &mut normalizer,
        "item/completed",
        json!({ "item": completed }),
    );

    assert_eq!(declined.len(), 2, "call then declined result");
    assert!(later.is_empty(), "no second result: {later:?}");
}

#[test]
fn account_rate_limit_updates_become_limit_events() {
    let mut normalizer = Normalizer::default();
    let params = json!({ "rateLimits": { "limitId": "codex",
        "primary": { "usedPercent": 12, "windowDurationMins": 300, "resetsAt": null } } });
    let seen = events(&mut normalizer, "account/rateLimits/updated", params);

    assert!(matches!(&seen[..], [AdapterEvent::LimitsObserved(limits)]
        if limits.windows[0].id == "codex:primary" && limits.windows[0].used_fraction == Some(0.12)));
}

fn thought(normalizer: &mut Normalizer, item: &str, index: u64, text: &str) -> Vec<AdapterEvent> {
    let params = json!({ "threadId": "th", "itemId": item, "summaryIndex": index, "delta": text });

    events(normalizer, "item/reasoning/summaryTextDelta", params)
}

#[test]
fn a_new_summary_part_starts_its_own_paragraph() {
    let mut normalizer = Normalizer::default();

    assert_eq!(
        thought(&mut normalizer, "r1", 0, "**First**"),
        vec![AdapterEvent::ReasoningDelta("**First**".into())]
    );
    assert_eq!(
        thought(&mut normalizer, "r1", 0, " more"),
        vec![AdapterEvent::ReasoningDelta(" more".into())]
    );
    assert_eq!(
        thought(&mut normalizer, "r1", 1, "**Second**"),
        vec![AdapterEvent::ReasoningDelta("\n\n**Second**".into())]
    );
}

#[test]
fn a_new_reasoning_item_does_not_start_with_a_break() {
    let mut normalizer = Normalizer::default();

    thought(&mut normalizer, "r1", 0, "a");

    assert_eq!(
        thought(&mut normalizer, "r2", 0, "b"),
        vec![AdapterEvent::ReasoningDelta("b".into())]
    );
}
