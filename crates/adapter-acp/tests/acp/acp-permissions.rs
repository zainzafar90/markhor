use markhor_adapter_acp::AcpAdapter;
use markhor_contract::adapter::{
    AdapterEvent, ApprovalAnswer, ApprovalDecision, TurnEndStatus, TurnHandle,
};
use markhor_contract::agent_controls::PermissionMode;
use markhor_contract::run_end::NoticeKind;
use serde_json::json;

use crate::fake_acp::{FakeAcp, collect, ended, run_to_end};
use crate::permission_world::{ALL, agent_answer, permission, start, until_approval};

#[tokio::test]
async fn a_permission_request_becomes_an_approval_card_and_allow_selects_allow_once() {
    let fake = FakeAcp::new(json!({ "prompt": [permission("execute", &ALL)] }));
    let (_adapter, mut handle) = start(&fake, PermissionMode::Ask);
    let (native_id, summary) = until_approval(&mut handle).await;

    assert!(summary.contains("Agent options: always allow, allow once, reject, always reject"));

    handle
        .decisions
        .send(ApprovalDecision {
            native_id,
            answer: ApprovalAnswer::Allow,
        })
        .await
        .unwrap();

    assert_eq!(
        ended(&run_to_end(&mut handle).await).0,
        TurnEndStatus::Completed
    );
    assert_eq!(
        agent_answer(&fake),
        json!({ "outcome": "selected", "optionId": "once" })
    );
}

#[tokio::test]
async fn deny_selects_a_reject_option() {
    let fake = FakeAcp::new(json!({ "prompt": [permission("execute", &ALL)] }));
    let (_adapter, mut handle) = start(&fake, PermissionMode::Ask);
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
async fn allow_with_no_allow_option_answers_cancelled_and_never_picks_a_reject() {
    let fake = FakeAcp::new(json!({ "prompt": [permission("edit", &[("no", "reject_once")])] }));
    let (_adapter, mut handle) = start(&fake, PermissionMode::Ask);
    let (native_id, _) = until_approval(&mut handle).await;

    handle
        .decisions
        .send(ApprovalDecision {
            native_id,
            answer: ApprovalAnswer::Allow,
        })
        .await
        .unwrap();
    run_to_end(&mut handle).await;

    assert_eq!(agent_answer(&fake), json!({ "outcome": "cancelled" }));
}

#[tokio::test]
async fn a_refused_allow_is_told_to_the_person() {
    let fake = FakeAcp::new(json!({ "prompt": [permission("edit", &[("no", "reject_once")])] }));
    let (_adapter, mut handle) = start(&fake, PermissionMode::Ask);
    let (native_id, _) = until_approval(&mut handle).await;

    handle
        .decisions
        .send(ApprovalDecision {
            native_id,
            answer: ApprovalAnswer::Allow,
        })
        .await
        .unwrap();

    let events = run_to_end(&mut handle).await;
    let kinds: Vec<NoticeKind> = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::Notice(notice) => Some(notice.kind),
            _ => None,
        })
        .collect();

    assert_eq!(kinds, [NoticeKind::ApprovalRefused], "{events:?}");
}

#[tokio::test]
async fn an_allowed_request_adds_no_refusal_notice() {
    let fake = FakeAcp::new(json!({ "prompt": [permission("execute", &ALL)] }));
    let (_adapter, mut handle) = start(&fake, PermissionMode::Ask);
    let (native_id, _) = until_approval(&mut handle).await;

    handle
        .decisions
        .send(ApprovalDecision {
            native_id,
            answer: ApprovalAnswer::Allow,
        })
        .await
        .unwrap();

    let events = run_to_end(&mut handle).await;

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::Notice(_))),
        "{events:?}"
    );
}

async fn session_card(fake: &FakeAcp) -> (bool, String, (AcpAdapter, TurnHandle)) {
    let (adapter, mut handle) = start(fake, PermissionMode::Ask);

    loop {
        match handle.events.recv().await {
            Some(AdapterEvent::ApprovalRequested {
                native_id,
                can_allow_session,
                ..
            }) => return (can_allow_session, native_id, (adapter, handle)),
            Some(AdapterEvent::Ended { .. }) | None => panic!("no approval was requested"),
            Some(_) => {}
        }
    }
}

#[tokio::test]
async fn an_always_option_offers_allow_for_session_and_selects_it() {
    let fake = FakeAcp::new(json!({ "prompt": [permission("execute", &ALL)] }));
    let (offered, native_id, (_adapter, mut handle)) = session_card(&fake).await;

    assert!(offered);

    handle
        .decisions
        .send(ApprovalDecision {
            native_id,
            answer: ApprovalAnswer::AllowSession,
        })
        .await
        .unwrap();
    run_to_end(&mut handle).await;

    assert_eq!(
        agent_answer(&fake),
        json!({ "outcome": "selected", "optionId": "always" })
    );
}

#[tokio::test]
async fn no_always_option_means_no_allow_for_session() {
    let options = [("once", "allow_once"), ("no", "reject_once")];
    let fake = FakeAcp::new(json!({ "prompt": [permission("execute", &options)] }));
    let (offered, _, _handle) = session_card(&fake).await;

    assert!(!offered);
}

#[tokio::test]
async fn a_stop_answers_a_waiting_permission_as_cancelled() {
    let fake = FakeAcp::new(json!({ "prompt": [permission("execute", &ALL)] }));
    let (_adapter, mut handle) = start(&fake, PermissionMode::Ask);

    until_approval(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Interrupted);
    assert_eq!(agent_answer(&fake), json!({ "outcome": "cancelled" }));
}
