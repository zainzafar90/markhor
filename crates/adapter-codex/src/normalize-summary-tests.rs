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
fn a_new_reasoning_item_starts_its_own_paragraph() {
    let mut normalizer = Normalizer::default();

    thought(&mut normalizer, "r1", 0, "a");

    assert_eq!(
        thought(&mut normalizer, "r2", 0, "b"),
        vec![AdapterEvent::ReasoningDelta("\n\nb".into())]
    );
}

fn content(normalizer: &mut Normalizer, item: &str, index: u64, text: &str) -> Vec<AdapterEvent> {
    let params = json!({ "threadId": "th", "itemId": item, "contentIndex": index, "delta": text });

    events(normalizer, "item/reasoning/textDelta", params)
}

#[test]
fn the_summary_and_content_streams_of_one_item_are_separate_parts() {
    let mut normalizer = Normalizer::default();

    thought(&mut normalizer, "r1", 0, "summary");

    assert_eq!(
        content(&mut normalizer, "r1", 0, "raw"),
        vec![AdapterEvent::ReasoningDelta("\n\nraw".into())]
    );
    assert_eq!(
        content(&mut normalizer, "r1", 0, " more"),
        vec![AdapterEvent::ReasoningDelta(" more".into())]
    );
    assert_eq!(
        content(&mut normalizer, "r1", 1, "next"),
        vec![AdapterEvent::ReasoningDelta("\n\nnext".into())]
    );
}

#[test]
fn the_first_reasoning_text_of_a_turn_has_no_break() {
    let mut normalizer = Normalizer::default();

    assert_eq!(
        content(&mut normalizer, "r1", 0, "first"),
        vec![AdapterEvent::ReasoningDelta("first".into())]
    );
}
