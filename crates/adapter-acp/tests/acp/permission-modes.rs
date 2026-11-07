use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision};
use markhor_contract::agent_controls::PermissionMode;
use serde_json::json;

use crate::fake_acp::{FakeAcp, run_to_end};
use crate::permission_world::{ALL, agent_answer, permission, start, until_approval};

#[tokio::test]
async fn full_access_answers_an_allow_kind_without_asking() {
    let fake = FakeAcp::new(json!({ "prompt": [permission("execute", &ALL)] }));
    let (_adapter, mut handle) = start(&fake, PermissionMode::FullAccess);
    let events = run_to_end(&mut handle).await;

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::ApprovalRequested { .. }))
    );
    assert_eq!(
        agent_answer(&fake),
        json!({ "outcome": "selected", "optionId": "once" })
    );
}

#[tokio::test]
async fn a_request_with_only_reject_options_still_asks_even_in_full_access() {
    let fake = FakeAcp::new(
        json!({ "prompt": [permission("execute", &[("no", "reject_once"), ("never", "reject_always")])] }),
    );
    let (_adapter, mut handle) = start(&fake, PermissionMode::FullAccess);
    let (native_id, _) = until_approval(&mut handle).await;

    handle
        .decisions
        .send(ApprovalDecision {
            native_id,
            answer: ApprovalAnswer::Deny,
        })
        .await
        .unwrap();
    run_to_end(&mut handle).await;

    assert_eq!(
        agent_answer(&fake),
        json!({ "outcome": "selected", "optionId": "no" })
    );
}

#[tokio::test]
async fn accept_edits_answers_an_edit_but_asks_for_a_command() {
    let fake = FakeAcp::new(json!({ "prompt": [permission("edit", &ALL)] }));
    let (_adapter, mut handle) = start(&fake, PermissionMode::AutoAcceptEdits);
    let events = run_to_end(&mut handle).await;

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::ApprovalRequested { .. }))
    );

    let fake = FakeAcp::new(json!({ "prompt": [permission("execute", &ALL)] }));
    let (_adapter, mut handle) = start(&fake, PermissionMode::AutoAcceptEdits);

    until_approval(&mut handle).await;
}

#[tokio::test]
async fn a_request_for_another_session_is_refused_and_never_reaches_a_person() {
    let mut other = permission("execute", &ALL);

    other["permission"]["sessionId"] = json!("someone-elses");

    let fake = FakeAcp::new(json!({ "prompt": [other] }));
    let (_adapter, mut handle) = start(&fake, PermissionMode::Ask);
    let events = run_to_end(&mut handle).await;
    let answer = fake
        .received()
        .into_iter()
        .find(|message| message["id"] == 901 && message.get("method").is_none())
        .unwrap();

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::ApprovalRequested { .. }))
    );
    assert_eq!(answer["error"]["code"], -32602);
}
