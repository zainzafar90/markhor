use markhor_contract::adapter::{AdapterEvent, SteerInput, TurnEndStatus, TurnRequest};
use markhor_contract::ids::CommandId;
use serde_json::{Value, json};

use crate::fake_codex::{FAKE_THREAD, FakeCodex, collect, ended, fake, fast_timeouts};

pub fn steer(text: &str) -> SteerInput {
    SteerInput {
        command_id: CommandId::new_v7(),
        text: text.to_owned(),
    }
}

/* steers go in before the handshake ends */
pub async fn steered(
    fake: &FakeCodex,
    request: TurnRequest,
    steers: &[SteerInput],
) -> Vec<AdapterEvent> {
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    for steer in steers {
        handle.steers.send(steer.clone()).await.unwrap();
    }

    collect(&mut handle).await
}

async fn run(frames: &str, steers: &[SteerInput]) -> (FakeCodex, Vec<AdapterEvent>) {
    let fake = fake("turn", frames);
    let events = steered(&fake, fake.request(false, None), steers).await;

    (fake, events)
}

pub fn delivered(events: &[AdapterEvent]) -> Vec<CommandId> {
    events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::SteerDelivered { command_id } => Some(*command_id),
            _ => None,
        })
        .collect()
}

pub fn steer_lines(fake: &FakeCodex) -> Vec<Value> {
    fake.sent()
        .into_iter()
        .filter(|line| line["method"] == "turn/steer")
        .collect()
}

fn end_status(events: &[AdapterEvent]) -> TurnEndStatus {
    match ended(events) {
        AdapterEvent::Ended { status, .. } => *status,
        _ => unreachable!(),
    }
}

#[tokio::test]
async fn steer_waits_for_the_turn_then_names_thread_turn_and_command() {
    let first = steer("look at the tests too");
    let (fake, _) = run("steer-taken.jsonl", std::slice::from_ref(&first)).await;
    let methods: Vec<Value> = fake
        .sent()
        .iter()
        .map(|line| line["method"].clone())
        .collect();
    let line = &steer_lines(&fake)[0];

    assert_eq!(
        methods[3..],
        [json!("turn/start"), json!("turn/steer")],
        "a steer sent at spawn is held behind turn/start"
    );
    assert!(line["id"].as_u64().is_some());
    assert_eq!(
        line["params"],
        json!({
            "threadId": FAKE_THREAD,
            "expectedTurnId": "turn-1",
            "clientUserMessageId": first.command_id.to_string(),
            "input": [{ "type": "text", "text": "look at the tests too", "text_elements": [] }],
        })
    );
}

#[tokio::test]
async fn steer_is_delivered_once_when_codex_echoes_its_user_message() {
    let first = steer("stop and explain");
    let (_, events) = run("steer-taken.jsonl", std::slice::from_ref(&first)).await;
    let at = |wanted: fn(&AdapterEvent) -> bool| events.iter().position(wanted).unwrap();

    assert_eq!(delivered(&events), [first.command_id]);
    assert!(
        at(|event| matches!(event, AdapterEvent::SteerDelivered { .. }))
            < at(|event| matches!(event, AdapterEvent::TextDelta(_))),
        "the item came before the answer to it: {events:?}"
    );
    assert!(
        !events.iter().any(|event| match event {
            AdapterEvent::ToolCall { .. } => true,
            AdapterEvent::TextDelta(text) => text == "steer",
            _ => false,
        }),
        "the user message item is not agent output"
    );
    assert_eq!(end_status(&events), TurnEndStatus::Completed);
}

#[tokio::test]
async fn three_steers_go_out_in_order_and_one_item_delivers_all_earlier() {
    let steers = [steer("one"), steer("two"), steer("three")];
    let (fake, events) = run("steer-three.jsonl", &steers).await;
    let texts: Vec<Value> = steer_lines(&fake)
        .iter()
        .map(|line| line["params"]["input"][0]["text"].clone())
        .collect();

    assert_eq!(texts, [json!("one"), json!("two"), json!("three")]);
    assert_eq!(
        delivered(&events),
        steers.map(|steer| steer.command_id),
        "each delivered once, in the order sent"
    );
}

#[tokio::test]
async fn accepted_steer_without_its_item_is_delivered_before_a_completed_end() {
    let first = steer("also add a test");
    let (_, events) = run("steer-pending.jsonl", std::slice::from_ref(&first)).await;
    let at = |wanted: fn(&AdapterEvent) -> bool| events.iter().position(wanted).unwrap();

    assert_eq!(delivered(&events), [first.command_id]);
    assert!(
        at(|event| matches!(event, AdapterEvent::SteerDelivered { .. }))
            < at(|event| matches!(event, AdapterEvent::Ended { .. })),
        "pending input of a completed turn is delivered before Ended"
    );
    assert_eq!(end_status(&events), TurnEndStatus::Completed);
}

#[tokio::test]
async fn refused_steer_is_not_delivered_and_the_turn_keeps_running() {
    let (fake, events) = run("steer-refused.jsonl", &[steer("too late")]).await;

    assert_eq!(steer_lines(&fake).len(), 1, "sent once, never retried");
    assert!(delivered(&events).is_empty());
    assert!(events.contains(&AdapterEvent::TextDelta("Steered".into())));
    assert_eq!(end_status(&events), TurnEndStatus::Completed);
    assert_eq!(
        fake.sent()
            .iter()
            .filter(|line| line["method"] == "turn/start")
            .count(),
        1,
        "a refusal never becomes a new turn"
    );
}

#[tokio::test]
async fn failed_turn_drops_its_accepted_steers_undelivered() {
    let (_, events) = run("steer-failed.jsonl", &[steer("never mind")]).await;

    assert!(delivered(&events).is_empty(), "the server requeues it");
    assert_eq!(end_status(&events), TurnEndStatus::Failed);
}
