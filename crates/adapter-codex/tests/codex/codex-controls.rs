use markhor_contract::adapter::AdapterEvent;
use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use serde_json::json;

use crate::fake_codex::{collect, fake, fast_timeouts};

#[tokio::test]
async fn chosen_mode_and_effort_reach_turn_start() {
    let fake = fake("turn", "text-turn.jsonl");
    let mut request = fake.request(false, None);

    request.controls.permission_mode = PermissionMode::FullAccess;
    request.controls.effort = Some("xhigh".to_owned());

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    let turn = &fake.sent()[3]["params"];

    assert_eq!(turn["approvalPolicy"], "never");
    assert_eq!(turn["sandboxPolicy"], json!({ "type": "dangerFullAccess" }));
    assert_eq!(turn["approvalsReviewer"], "user");
    assert_eq!(turn["effort"], "xhigh");
}

#[tokio::test]
async fn plan_on_starts_experimental_with_plan_mode_and_yields_the_card_call() {
    let fake = fake("turn", "plan-turn.jsonl");
    let mut request = fake.request(false, Some("gpt-5"));

    request.controls.plan = PlanMode::On;

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let sent = fake.sent();
    let mode = &sent[3]["params"]["collaborationMode"];

    assert_eq!(sent[0]["params"]["capabilities"]["experimentalApi"], true);
    assert_eq!(mode["mode"], "plan");
    assert_eq!(mode["settings"]["model"], "gpt-5");
    assert!(events.iter().any(|event| matches!(
        event,
        AdapterEvent::ToolCall { name, input, .. }
            if name == "ExitPlanMode" && input.contains("# Ship it")
    )));
}

#[tokio::test]
async fn plan_off_still_starts_experimental_and_keeps_modes_off_the_wire() {
    let fake = fake("turn", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    collect(&mut handle).await;

    let sent = fake.sent();

    assert_eq!(sent[0]["params"]["capabilities"]["experimentalApi"], true);
    assert!(sent[3]["params"].get("collaborationMode").is_none());
}

#[tokio::test]
async fn a_resumed_thread_with_plan_off_names_default_so_a_stored_plan_mode_cannot_stick() {
    let fake = fake("turn", "text-turn.jsonl");
    let mut request = fake.request(true, Some("gpt-5"));

    request.native_session_id.0 = crate::fake_codex::FAKE_THREAD.into();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    let sent = fake.sent();
    let turn = sent.iter().find(|l| l["method"] == "turn/start").unwrap();

    assert_eq!(sent[0]["params"]["capabilities"]["experimentalApi"], true);
    assert_eq!(turn["params"]["collaborationMode"]["mode"], "default");
}
