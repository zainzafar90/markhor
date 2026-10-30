use markhor_contract::adapter::{AdapterEvent, SteerInput, TurnEndStatus};
use markhor_contract::ids::CommandId;
use serde_json::json;

use crate::fake_opencode::{collect, ended, fake_with, fast_timeouts, text_of, wait_for_text};

#[tokio::test]
async fn reconnect_recovers_steer_delivery_before_its_answer_and_stops_at_foreign_input() {
    let command_id = CommandId::new_v7();
    let inbox = format!("msg_markhor_steer_ses_fake1:{command_id}");
    let fake = fake_with("steer-reconnect", json!({"fill": {"steer": inbox}}));
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_text(&mut handle).await;
    handle
        .steers
        .send(SteerInput {
            command_id,
            text: "also say after".into(),
        })
        .await
        .unwrap();

    let events = collect(&mut handle).await;
    let delivered: Vec<_> = events
        .iter()
        .filter(|event| matches!(event, AdapterEvent::SteerDelivered { .. }))
        .collect();

    assert_eq!(delivered, [&AdapterEvent::SteerDelivered { command_id }]);
    assert_eq!(text_of(&events), "after");
    assert!(
        events
            .iter()
            .position(|event| matches!(event, AdapterEvent::SteerDelivered { .. }))
            < events
                .iter()
                .position(|event| matches!(event, AdapterEvent::TextDelta(_)))
    );
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    ));
    assert!(
        fake.requests()
            .iter()
            .all(|request| request["method"] != "DELETE")
    );
}
