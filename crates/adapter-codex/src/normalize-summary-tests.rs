use markhor_contract::adapter::AdapterEvent;
use serde_json::json;

use crate::normalize::Normalizer;
use crate::normalize_tests::events;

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
