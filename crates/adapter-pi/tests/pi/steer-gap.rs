use markhor_contract::adapter::{AdapterEvent, SteerInput, TurnEndStatus, TurnRequest};
use markhor_contract::ids::CommandId;
use serde_json::json;

use crate::fake_pi::{collect, ended, fake, fast_timeouts, wait_for};

#[tokio::test]
async fn steering_after_agent_end_uses_the_queue_only_command_so_no_new_run_starts() {
    let fake = fake("turn", "steer-gap.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, |event| {
        matches!(event,
        AdapterEvent::TextDelta(text) if text == "completion gap")
    })
    .await;
    handle
        .steers
        .send(SteerInput {
            command_id: CommandId::new_v7(),
            text: "one".into(),
        })
        .await
        .unwrap();

    let events = collect(&mut handle).await;
    let steered = fake
        .sent()
        .into_iter()
        .find(|line| line["message"] == "one")
        .unwrap();

    assert_eq!(steered, json!({"type": "steer", "message": "one"}));
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn refused_queue_clearing_keeps_the_outcome_unknown_and_prevents_parking() {
    let fake = fake("turn", "steer-clear-failed.jsonl");
    let warm = TurnRequest {
        keep_warm: true,
        cut: None,
        spawn: Default::default(),
        ..fake.request(false, None)
    };
    let (_adapter, mut handle) = fake.start(fast_timeouts(), warm);

    wait_for(&mut handle, |event| {
        matches!(event, AdapterEvent::SessionStarted { .. })
    })
    .await;
    handle
        .steers
        .send(SteerInput {
            command_id: CommandId::new_v7(),
            text: "one".into(),
        })
        .await
        .unwrap();

    let events = collect(&mut handle).await;

    assert!(!events.contains(&AdapterEvent::Parked));
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Unknown,
            error: Some(_),
        }
    ));
}

#[tokio::test]
async fn a_late_steer_acknowledgement_is_settled_before_queue_clearing() {
    let fake = fake("turn", "steer-late-answer.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, |event| {
        matches!(event, AdapterEvent::SessionStarted { .. })
    })
    .await;
    handle
        .steers
        .send(SteerInput {
            command_id: CommandId::new_v7(),
            text: "one".into(),
        })
        .await
        .unwrap();

    let events = collect(&mut handle).await;

    assert!(
        matches!(
            ended(&events),
            AdapterEvent::Ended {
                status: TurnEndStatus::Completed,
                error: None,
            }
        ),
        "{events:?}"
    );
    assert!(fake.sent().iter().any(|line| line["type"] == "clear_queue"));
}
