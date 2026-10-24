use serde_json::{Value, json};
use zenro_contract::adapter::AdapterEvent;
use zenro_contract::usage::Usage;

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
fn usage_sums_updates_and_takes_cache_out_of_input() {
    let mut normalizer = Normalizer::default();
    let updates = [
        json!({ "inputTokens": 100, "cachedInputTokens": 80, "outputTokens": 5,
                "reasoningOutputTokens": 3 }),
        json!({ "inputTokens": 50, "cachedInputTokens": 40, "cacheWriteInputTokens": 6,
                "outputTokens": 5, "reasoningOutputTokens": 0 }),
    ];

    for last in updates {
        events(
            &mut normalizer,
            "thread/tokenUsage/updated",
            json!({ "tokenUsage": { "last": last } }),
        );
    }

    let done = json!({ "turn": { "id": "t", "status": "completed" } });

    assert_eq!(
        events(&mut normalizer, "turn/completed", done),
        vec![AdapterEvent::Usage(Usage {
            uncached_input_tokens: 24,
            cache_read_tokens: Some(120),
            cache_write_tokens: Some(6),
            cache_write_5m_tokens: None,
            cache_write_1h_tokens: None,
            output_tokens: 10,
            reported_cost_usd: None,
        })]
    );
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

    let declined = normalizer.declined(&tool, "Denied in Zenro.");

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
