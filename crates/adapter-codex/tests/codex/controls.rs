use markhor_contract::adapter::{Adapter, AdapterError};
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
async fn plan_mode_is_refused_before_codex_starts() {
    let fake = fake("turn", "text-turn.jsonl");
    let mut request = fake.request(false, None);

    request.controls.plan = PlanMode::On;

    let started = fake.adapter(fast_timeouts()).start_turn(request);

    assert!(matches!(started, Err(AdapterError::InvalidRequest(_))));
    assert!(!fake.log.join("args").exists());
}
