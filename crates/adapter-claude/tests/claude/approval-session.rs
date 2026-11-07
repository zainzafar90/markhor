use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision, TurnHandle};

use crate::approval::{completed, controls};
use crate::fake_claude::{collect, ended, fake, fast_timeouts, next_event};

async fn answer(handle: &mut TurnHandle, answer: ApprovalAnswer) {
    loop {
        match next_event(handle).await {
            Some(AdapterEvent::ApprovalRequested { .. }) => break,
            Some(_) => {}
            None => panic!("approval never arrived"),
        }
    }

    let decision = ApprovalDecision {
        native_id: "req-1".into(),
        answer,
    };

    handle.decisions.send(decision).await.unwrap();
}

fn granted() -> AdapterEvent {
    AdapterEvent::ApprovalSessionGranted {
        native_id: "req-1".into(),
    }
}

#[tokio::test]
async fn a_session_grant_is_announced_once_claude_has_the_reply() {
    let fake = fake("approve", "approval-session.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    answer(&mut handle, ApprovalAnswer::AllowSession).await;

    let events = collect(&mut handle).await;

    assert_eq!(ended(&events), &completed());
    assert!(events.contains(&granted()), "{events:?}");
    assert!(
        controls(&fake)[0]
            .to_string()
            .contains("updatedPermissions")
    );
}

#[tokio::test]
async fn a_plain_allow_announces_no_grant() {
    let fake = fake("approve", "approval-session.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    answer(&mut handle, ApprovalAnswer::Allow).await;

    let events = collect(&mut handle).await;

    assert_eq!(ended(&events), &completed());
    assert!(!events.contains(&granted()), "{events:?}");
}

#[tokio::test]
async fn the_grant_precedes_ended_when_the_turn_completes_at_once() {
    let fake = fake("approve", "approval-session.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    answer(&mut handle, ApprovalAnswer::AllowSession).await;

    let events = collect(&mut handle).await;
    let grant = events.iter().position(|event| *event == granted());
    let end = events
        .iter()
        .position(|event| matches!(event, AdapterEvent::Ended { .. }));

    assert!(grant.is_some() && grant < end, "{events:?}");
}
