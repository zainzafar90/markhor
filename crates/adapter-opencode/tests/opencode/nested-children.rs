use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};

use crate::approval::{calls_eventually, wait_for_approval};
use crate::fake_opencode::{collect, ended, fake, fast_timeouts};

#[tokio::test]
async fn a_grandchild_session_ask_is_shown_instead_of_hanging_the_turn() {
    let fake = fake("nested-children-turn");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    match wait_for_approval(&mut handle).await {
        AdapterEvent::ApprovalRequested { native_id, .. } => assert_eq!(native_id, "per_grand"),
        other => panic!("expected an approval: {other:?}"),
    }

    handle.request_interrupt();
    collect(&mut handle).await;
}

#[tokio::test]
async fn a_stop_also_interrupts_every_sub_agent_session() {
    let fake = fake("nested-children-turn");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_approval(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            ..
        }
    ));

    for session in ["ses_fake1", "ses_fake1_child", "ses_fake1_grand"] {
        let path = format!("/api/session/{session}/interrupt");

        assert_eq!(
            calls_eventually(&fake, "POST", &path, 1).await.len(),
            1,
            "{path}"
        );
    }
}
