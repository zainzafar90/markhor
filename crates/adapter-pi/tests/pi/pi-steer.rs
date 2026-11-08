use markhor_contract::adapter::{
    Adapter, AdapterEvent, SteerInput, TurnEndStatus, TurnHandle, TurnRequest,
};
use markhor_contract::ids::CommandId;
use serde_json::json;

use crate::fake_pi::{FakePi, collect, ended, fake, fast_timeouts, wait_for};

const COMPLETED: AdapterEvent = AdapterEvent::Ended {
    status: TurnEndStatus::Completed,
    error: None,
};

/* the server steers only after SessionStarted */
async fn steer(handle: &mut TurnHandle, texts: &[&str]) -> Vec<CommandId> {
    wait_for(handle, |event| {
        matches!(event, AdapterEvent::SessionStarted { .. })
    })
    .await;

    let mut ids = Vec::new();

    for text in texts {
        let command_id = CommandId::new_v7();

        handle
            .steers
            .send(SteerInput {
                command_id,
                text: (*text).to_owned(),
            })
            .await
            .unwrap();
        ids.push(command_id);
    }

    ids
}

fn delivered(events: &[AdapterEvent]) -> Vec<CommandId> {
    events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::SteerDelivered { command_id } => Some(*command_id),
            _ => None,
        })
        .collect()
}

fn sent_types(fake: &FakePi) -> Vec<String> {
    let sent = fake.sent();

    sent.iter().map(|line| line["type"].to_string()).collect()
}

#[tokio::test]
async fn three_steers_are_sent_as_pi_steer_prompts_and_delivered_in_order() {
    let fake = fake("turn", "steer-turn.jsonl");
    let (adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    assert!(adapter.capabilities().steer);

    let ids = steer(&mut handle, &["one", "two", "three"]).await;
    let events = collect(&mut handle).await;

    assert_eq!(delivered(&events), ids);
    assert_eq!(*ended(&events), COMPLETED);

    let steered = events
        .iter()
        .position(|event| matches!(event, AdapterEvent::SteerDelivered { .. }));
    let answer = events
        .iter()
        .position(|event| *event == AdapterEvent::TextDelta("Steered".into()));

    assert!(steered < answer, "delivered before the steered answer");

    let prompts = fake.prompts();

    assert_eq!(
        prompts[0]["streamingBehavior"], "followUp",
        "busy pi queues"
    );
    assert_eq!(
        prompts[1..],
        ["one", "two", "three"].map(|text| json!({
            "type": "steer",
            "message": text,
        }))
    );
}

#[tokio::test]
async fn a_refused_steer_is_not_delivered_and_the_turn_and_next_steer_go_on() {
    let fake = fake("turn", "steer-refused.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    let ids = steer(&mut handle, &["one", "two"]).await;
    let events = collect(&mut handle).await;

    assert_eq!(delivered(&events), [ids[1]], "only the accepted one");
    assert_eq!(*ended(&events), COMPLETED);
    assert_eq!(fake.prompts().len(), 3);
}

#[tokio::test]
async fn a_steer_pi_still_holds_at_the_end_is_cleared_before_parking() {
    let fake = fake("turn", "steer-held.jsonl");
    let warm = TurnRequest {
        keep_warm: true,
        cut: None,
        spawn: Default::default(),
        ..fake.request(false, None)
    };
    let (_adapter, mut handle) = fake.start(fast_timeouts(), warm);

    steer(&mut handle, &["one"]).await;

    let events = collect(&mut handle).await;

    assert!(delivered(&events).is_empty(), "the server requeues it");
    assert_eq!(events[events.len() - 2], AdapterEvent::Parked);
    assert_eq!(
        sent_types(&fake)[3..],
        ["\"clear_queue\"", "\"get_session_stats\""],
        "cleared before the warm pi waits"
    );
}

#[tokio::test]
async fn an_unanswered_steer_holds_the_next_and_keeps_pi_from_parking() {
    let fake = fake("turn", "steer-unanswered.jsonl");
    let warm = TurnRequest {
        keep_warm: true,
        cut: None,
        spawn: Default::default(),
        ..fake.request(false, None)
    };
    let (_adapter, mut handle) = fake.start(fast_timeouts(), warm);

    steer(&mut handle, &["one", "two"]).await;

    let events = collect(&mut handle).await;

    assert!(delivered(&events).is_empty());
    assert!(!events.contains(&AdapterEvent::Parked), "{events:?}");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Unknown,
            error: Some(_),
        }
    ));

    let prompts = fake.prompts();

    assert_eq!(prompts.len(), 2, "two waits for one's answer");
    assert_eq!(prompts[1]["message"], "one");
}
