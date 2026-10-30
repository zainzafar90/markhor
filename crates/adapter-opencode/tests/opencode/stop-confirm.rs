use std::time::Duration;

use markhor_adapter_opencode::Timeouts;
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use serde_json::json;

use crate::approval::wait_for_approval;
use crate::fake_opencode::{collect, ended, fake_with, fast_timeouts, wait_for_text};

fn status(events: &[AdapterEvent]) -> TurnEndStatus {
    match ended(events) {
        AdapterEvent::Ended { status, .. } => *status,
        other => panic!("not an end: {other:?}"),
    }
}

async fn stopped_with_a_refusing_child(extra: serde_json::Value) -> TurnEndStatus {
    let fake = fake_with("nested-children-turn", extra);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_approval(&mut handle).await;
    handle.request_interrupt();

    status(&collect(&mut handle).await)
}

#[tokio::test]
async fn a_child_that_refuses_the_stop_while_busy_leaves_the_stop_unknown() {
    let extra = json!({
        "child_interrupt_result": false,
        "busy": {"session": "ses_fake1_child", "polls": 50}
    });

    assert_eq!(
        stopped_with_a_refusing_child(extra).await,
        TurnEndStatus::Unknown
    );
}

#[tokio::test]
async fn an_activity_listing_of_the_wrong_shape_is_no_proof_that_a_child_is_idle() {
    let extra = json!({"child_interrupt_result": false, "active_data": null});

    assert_eq!(
        stopped_with_a_refusing_child(extra).await,
        TurnEndStatus::Unknown
    );
}

#[tokio::test]
async fn a_busy_session_the_stop_never_saw_leaves_the_stop_unknown() {
    let extra = json!({"busy": {"session": "ses_created_around_stop", "polls": 50}});

    assert_eq!(
        stopped_with_a_refusing_child(extra).await,
        TurnEndStatus::Unknown
    );
}

#[tokio::test]
async fn a_child_that_refuses_the_stop_because_it_is_idle_is_stopped() {
    let extra = json!({"child_interrupt_result": false});

    assert_eq!(
        stopped_with_a_refusing_child(extra).await,
        TurnEndStatus::Interrupted
    );
}

#[tokio::test]
async fn a_stop_whose_server_goes_silent_is_unknown_not_interrupted() {
    let timeouts = Timeouts {
        interrupt_grace: Duration::from_secs(8),
        ..fast_timeouts()
    };
    let fake = fake_with("hang-turn", json!({}));
    let (_adapter, mut handle) = fake.start(timeouts, fake.request());

    wait_for_text(&mut handle).await;
    tokio::time::sleep(Duration::from_millis(600)).await;
    handle.request_interrupt();

    assert_eq!(status(&collect(&mut handle).await), TurnEndStatus::Unknown);
}
