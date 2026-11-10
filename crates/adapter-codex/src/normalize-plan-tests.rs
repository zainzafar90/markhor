use markhor_contract::adapter::AdapterEvent;
use serde_json::{Value, json};

use crate::normalize::Normalizer;

fn events(normalizer: &mut Normalizer, params: Value) -> Vec<AdapterEvent> {
    normalizer
        .notification("turn/plan/updated", &params, Some("th"), false)
        .events
}

fn plan(step: &str, status: &str) -> Value {
    json!({ "threadId": "th", "turnId": "t1", "explanation": null,
            "plan": [{ "step": step, "status": status }] })
}

#[test]
fn each_plan_update_becomes_a_finished_update_plan_call() {
    let mut normalizer = Normalizer::default();
    let first = events(&mut normalizer, plan("Read the code", "inProgress"));
    let second = events(&mut normalizer, plan("Read the code", "completed"));

    let [
        AdapterEvent::ToolCall {
            tool_id,
            name,
            input,
        },
        AdapterEvent::ToolResult { .. },
    ] = first.as_slice()
    else {
        panic!("unexpected events: {first:?}");
    };
    let input: Value = serde_json::from_str(input).unwrap_or_default();

    assert_eq!(name, "update_plan");
    assert_eq!(tool_id, "plan:t1:1");
    assert_eq!(input["plan"][0]["status"], "inProgress");
    assert!(matches!(&second[0], AdapterEvent::ToolCall { tool_id, .. } if tool_id == "plan:t1:2"));
}

#[test]
fn a_sub_agent_threads_plan_is_not_the_parents() {
    let mut normalizer = Normalizer::default();
    let mut child = plan("Child step", "pending");

    child["threadId"] = json!("child");

    assert!(events(&mut normalizer, child).is_empty());
}

#[test]
fn a_plan_update_without_a_plan_emits_nothing() {
    let mut normalizer = Normalizer::default();

    assert!(events(&mut normalizer, json!({ "threadId": "th", "turnId": "t1" })).is_empty());
}

fn completed(item: Value) -> Vec<AdapterEvent> {
    let params = json!({ "threadId": "th", "turnId": "t1", "completedAtMs": 1, "item": item });

    Normalizer::default()
        .notification("item/completed", &params, Some("th"), false)
        .events
}

#[test]
fn a_completed_plan_item_becomes_the_claude_plan_card_call() {
    let events = completed(json!({ "type": "plan", "id": "p1", "text": "# Ship it\n- step" }));

    let [
        AdapterEvent::ToolCall {
            tool_id,
            name,
            input,
        },
        AdapterEvent::ToolResult {
            is_error: false, ..
        },
    ] = events.as_slice()
    else {
        panic!("unexpected events: {events:?}");
    };
    let input: Value = serde_json::from_str(input).unwrap_or_default();

    assert_eq!(name, "ExitPlanMode");
    assert_eq!(tool_id, "proposed-plan:p1");
    assert_eq!(
        input,
        json!({ "plan": "# Ship it\n- step", "title": "Ship it" })
    );
}

#[test]
fn a_plan_item_without_text_emits_nothing() {
    assert!(completed(json!({ "type": "plan", "id": "p1", "text": "  " })).is_empty());
}

#[test]
fn plan_deltas_and_the_started_item_draw_nothing() {
    let mut normalizer = Normalizer::default();
    let delta = json!({ "threadId": "th", "turnId": "t1", "itemId": "p1", "delta": "# Sh" });
    let started = json!({ "threadId": "th", "turnId": "t1", "startedAtMs": 1,
                          "item": { "type": "plan", "id": "p1", "text": "" } });

    assert!(
        normalizer
            .notification("item/plan/delta", &delta, Some("th"), false)
            .events
            .is_empty()
    );
    assert!(
        normalizer
            .notification("item/started", &started, Some("th"), false)
            .events
            .is_empty()
    );
}
