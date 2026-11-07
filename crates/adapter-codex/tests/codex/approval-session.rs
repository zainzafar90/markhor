use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision, TurnHandle};
use serde_json::json;

use crate::fake_codex::{collect, fake, fast_timeouts, next_event};

async fn answer(handle: &mut TurnHandle, answer: ApprovalAnswer) {
    loop {
        match next_event(handle).await {
            Some(AdapterEvent::ApprovalRequested { .. }) => break,
            Some(_) => {}
            None => panic!("turn ended before any approval"),
        }
    }

    let decision = ApprovalDecision {
        native_id: "100".into(),
        answer,
    };

    handle.decisions.send(decision).await.unwrap();
}

fn granted() -> AdapterEvent {
    AdapterEvent::ApprovalSessionGranted {
        native_id: "100".into(),
    }
}

#[tokio::test]
async fn a_session_grant_is_announced_once_codex_has_the_reply() {
    let fake = fake("turn", "approval-accept.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    answer(&mut handle, ApprovalAnswer::AllowSession).await;

    let events = collect(&mut handle).await;

    assert_eq!(
        fake.sent()[4],
        json!({ "id": 100, "result": { "decision": "acceptForSession" } })
    );
    assert!(events.contains(&granted()), "{events:?}");
}

#[tokio::test]
async fn a_plain_allow_announces_no_grant() {
    let fake = fake("turn", "approval-accept.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    answer(&mut handle, ApprovalAnswer::Allow).await;

    let events = collect(&mut handle).await;

    assert!(!events.contains(&granted()), "{events:?}");
}

#[tokio::test]
async fn the_grant_precedes_ended_when_the_turn_completes_at_once() {
    let fake = fake("turn", "approval-accept.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    answer(&mut handle, ApprovalAnswer::AllowSession).await;

    let events = collect(&mut handle).await;
    let grant = events.iter().position(|event| *event == granted());
    let end = events
        .iter()
        .position(|event| matches!(event, AdapterEvent::Ended { .. }));

    assert!(grant.is_some() && grant < end, "{events:?}");
}
