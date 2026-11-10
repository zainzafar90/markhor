use std::time::Duration;

use markhor_contract::adapter::{
    AdapterEvent, ApprovalAnswer, ApprovalDecision, TurnEndStatus, TurnHandle,
};
use serde_json::{Value, json};
use tokio::sync::mpsc::error::TryRecvError;

use crate::fake_opencode::{FakeOpenCode, collect, ended, fake, fast_timeouts, next_event};

pub const REPLY: &str = "/api/session/ses_fake1/permission/per_1/reply";

pub async fn wait_for_approval(handle: &mut TurnHandle) -> AdapterEvent {
    loop {
        match next_event(handle).await {
            Some(event @ AdapterEvent::ApprovalRequested { .. }) => return event,
            Some(_) => continue,
            None => panic!("turn ended before any approval"),
        }
    }
}

pub async fn decide(handle: &TurnHandle, allow: bool) {
    let answer = if allow {
        ApprovalAnswer::Allow
    } else {
        ApprovalAnswer::Deny
    };

    decide_with(handle, answer).await;
}

pub async fn decide_with(handle: &TurnHandle, answer: ApprovalAnswer) {
    let decision = ApprovalDecision {
        native_id: "per_1".into(),
        answer,
    };

    handle.decisions.send(decision).await.unwrap();
}

/* spawned replies may land after the end */
pub async fn calls_eventually(
    fake: &FakeOpenCode,
    method: &str,
    path: &str,
    count: usize,
) -> Vec<Value> {
    for _ in 0..100 {
        let calls = fake.calls(method, path);

        if calls.len() >= count {
            return calls;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    fake.calls(method, path)
}

pub fn assert_completed(events: &[AdapterEvent]) {
    assert!(matches!(
        ended(events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

async fn answered(answer: ApprovalAnswer) -> Vec<Value> {
    let fake = fake("permission-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    assert_eq!(
        wait_for_approval(&mut handle).await,
        AdapterEvent::ApprovalRequested {
            native_id: "per_1".into(),
            tool_name: "bash".into(),
            summary: "rm -rf /tmp/x".into(),
            can_allow_session: false,
            origin: None,
        }
    );

    decide_with(&handle, answer).await;
    assert_completed(&collect(&mut handle).await);

    fake.calls("POST", REPLY)
        .into_iter()
        .map(|call| call["body"].clone())
        .collect()
}

#[tokio::test]
async fn allow_replies_once() {
    assert_eq!(
        answered(ApprovalAnswer::Allow).await,
        [json!({"decision": "once"})]
    );
}

#[tokio::test]
async fn allow_session_never_replies_always() {
    assert_eq!(
        answered(ApprovalAnswer::AllowSession).await,
        [json!({"decision": "once"})]
    );
}

#[tokio::test]
async fn deny_replies_reject_with_a_message() {
    assert_eq!(
        answered(ApprovalAnswer::Deny).await,
        [json!({"decision": "reject", "message": "Denied in Markhor"})]
    );
}

#[tokio::test]
async fn the_watchdog_waits_while_an_approval_is_pending() {
    let fake = fake("permission-turn");
    let timeouts = fast_timeouts();
    let silence = Duration::from_secs(1);

    let (_adapter, mut handle) = fake.start(
        markhor_adapter_opencode::Timeouts {
            silence,
            ..timeouts
        },
        fake.request(),
    );

    wait_for_approval(&mut handle).await;
    tokio::time::sleep(silence * 3).await;

    assert!(matches!(handle.events.try_recv(), Err(TryRecvError::Empty)));

    decide(&handle, true).await;
    assert_completed(&collect(&mut handle).await);
}
