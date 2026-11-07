use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterEvent, ApprovalAnswer, ApprovalDecision};

use crate::fake_claude::{collect, fast_timeouts};
use crate::warm::{next_turn, parked_then_completed, run, warm_request};
use crate::warm_mode::{wait_marker, waking};

#[tokio::test]
async fn parked_wake_approval_is_serviced_before_waiting_for_its_result() {
    let fake = waking(false);

    fake.env("FAKE_CLAUDE_WAKE_APPROVAL_RESULT", "1");

    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);

    run(&adapter, first.clone()).await;
    wait_marker(&fake, "wake-started").await;
    tokio::time::sleep(Duration::from_millis(100)).await;

    let mut handle = adapter
        .start_turn(next_turn(&first, "Second prompt"))
        .unwrap();
    let approval = tokio::time::timeout(Duration::from_secs(1), async {
        while let Some(event) = handle.events.recv().await {
            if let AdapterEvent::ApprovalRequested { native_id, .. } = event {
                return Some(native_id);
            }
        }

        None
    })
    .await
    .ok()
    .flatten();

    if let Some(native_id) = &approval {
        assert!(!fake.logged("stdin").contains("Second prompt"));
        handle
            .decisions
            .send(ApprovalDecision {
                native_id: native_id.clone(),
                answer: ApprovalAnswer::Allow,
            })
            .await
            .unwrap();
    } else {
        handle.request_interrupt();
    }

    let events = collect(&mut handle).await;

    adapter.release_warm(first.conversation_id).await.unwrap();

    assert_eq!(
        approval.as_deref(),
        Some("wake-approval"),
        "wake approval was stranded"
    );
    assert!(parked_then_completed(&events), "{events:?}");
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::ApprovalRequested { .. })),
        "held approval replayed twice"
    );
}
