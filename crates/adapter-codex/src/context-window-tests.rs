use markhor_contract::adapter::AdapterEvent;
use markhor_contract::context_window::{CompactTrigger, Compaction, ContextFill};
use serde_json::{Value, json};

use crate::normalize::Normalizer;

fn feed(normalizer: &mut Normalizer, method: &str, params: Value) -> Vec<AdapterEvent> {
    normalizer
        .notification(method, &params, Some("th"), false)
        .events
}

fn usage(last_total: u64, window: Value) -> Value {
    let breakdown = json!({ "totalTokens": last_total, "inputTokens": last_total - 90,
        "cachedInputTokens": 0, "outputTokens": 90, "reasoningOutputTokens": 0 });

    json!({ "tokenUsage": { "total": breakdown, "last": breakdown, "modelContextWindow": window } })
}

fn compaction_item() -> Value {
    json!({ "item": { "type": "contextCompaction", "id": "cmp_1" } })
}

fn done(normalizer: &mut Normalizer) -> Vec<AdapterEvent> {
    feed(
        normalizer,
        "turn/completed",
        json!({ "turn": { "status": "completed" } }),
    )
}

fn context(events: &[AdapterEvent]) -> Option<ContextFill> {
    events.iter().find_map(|event| match event {
        AdapterEvent::Context(fill) => Some(*fill),
        _ => None,
    })
}

#[test]
fn fill_is_the_last_request_and_window_the_models() {
    let mut normalizer = Normalizer::default();

    feed(
        &mut normalizer,
        "thread/tokenUsage/updated",
        usage(13_837, json!(258_400)),
    );

    assert_eq!(
        context(&done(&mut normalizer)),
        Some(ContextFill {
            used_tokens: 13_837,
            window_tokens: Some(258_400),
        })
    );
}

#[test]
fn a_missing_or_zero_window_stays_unknown() {
    let mut normalizer = Normalizer::default();

    feed(
        &mut normalizer,
        "thread/tokenUsage/updated",
        usage(500, json!(0)),
    );

    assert_eq!(context(&done(&mut normalizer)).unwrap().window_tokens, None);
}

#[test]
fn a_compaction_item_starting_is_automatic_unless_the_turn_is_compact() {
    let mut automatic = Normalizer::default();
    let mut manual = Normalizer::new(true);

    assert_eq!(
        feed(&mut automatic, "item/started", compaction_item()),
        vec![AdapterEvent::Compacting(CompactTrigger::Auto)]
    );
    assert_eq!(
        feed(&mut manual, "item/started", compaction_item()),
        vec![AdapterEvent::Compacting(CompactTrigger::Manual)]
    );
}

#[test]
fn a_compaction_item_is_reported_and_drops_the_stale_fill() {
    let mut normalizer = Normalizer::default();

    feed(
        &mut normalizer,
        "thread/tokenUsage/updated",
        usage(180_000, json!(258_400)),
    );

    let compacted = feed(&mut normalizer, "item/completed", compaction_item());

    assert_eq!(
        compacted,
        vec![AdapterEvent::Compacted(Compaction {
            before_tokens: None,
            after_tokens: None,
        })]
    );
    assert_eq!(context(&done(&mut normalizer)), None);
}

#[test]
fn a_compact_turn_never_reports_its_own_summary_request_as_the_fill() {
    let mut normalizer = Normalizer::new(true);

    feed(&mut normalizer, "item/completed", compaction_item());
    feed(
        &mut normalizer,
        "thread/tokenUsage/updated",
        usage(180_000, json!(258_400)),
    );

    assert_eq!(context(&done(&mut normalizer)), None);
}
