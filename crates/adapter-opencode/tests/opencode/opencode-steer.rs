use std::time::{Duration, Instant};

use markhor_adapter_opencode::Timeouts;
use markhor_contract::adapter::{AdapterEvent, SteerInput, TurnEndStatus};
use markhor_contract::ids::CommandId;
use serde_json::{Value, json};

use crate::fake_opencode::{
    FakeOpenCode, collect, ended, fake, fake_with, fast_timeouts, text_of, wait_for_text,
};

const PROMPT: &str = "/api/session/ses_fake1/prompt";

pub fn steer(text: &str) -> SteerInput {
    SteerInput {
        command_id: CommandId::new_v7(),
        text: text.to_owned(),
    }
}

pub fn inbox(steer: &SteerInput) -> String {
    format!("msg_markhor_steer_ses_fake1:{}", steer.command_id)
}

pub fn hold(steer_hold: Duration) -> Timeouts {
    Timeouts {
        steer_hold,
        ..fast_timeouts()
    }
}

/* steers go in after the first text */
pub async fn steered(
    fake: &FakeOpenCode,
    timeouts: Timeouts,
    steers: &[SteerInput],
) -> (Vec<AdapterEvent>, Duration) {
    let (_adapter, mut handle) = fake.start(timeouts, fake.request());

    wait_for_text(&mut handle).await;

    let sent = Instant::now();

    for steer in steers {
        handle.steers.send(steer.clone()).await.unwrap();
    }

    (collect(&mut handle).await, sent.elapsed())
}

fn steer_bodies(fake: &FakeOpenCode) -> Vec<Value> {
    fake.calls("POST", PROMPT)
        .into_iter()
        .map(|call| call["body"].clone())
        .filter(|body| body["delivery"] == "steer")
        .collect()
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

pub fn completed(events: &[AdapterEvent]) -> bool {
    matches!(
        ended(events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    )
}

#[tokio::test]
async fn three_steers_post_once_each_in_order_and_deliver_in_order() {
    let fake = fake("steer-turn");
    let steers = [steer("first"), steer("second"), steer("third")];
    let retried = [&steers[..2], &steers[1..2], &steers[2..]].concat();

    let (events, _) = steered(&fake, fast_timeouts(), &retried).await;
    let ids: Vec<CommandId> = steers.iter().map(|steer| steer.command_id).collect();

    assert_eq!(
        steer_bodies(&fake),
        steers
            .iter()
            .map(|steer| json!({"id": inbox(steer), "text": steer.text, "delivery": "steer"}))
            .collect::<Vec<_>>()
    );
    assert_eq!(delivered(&events), ids);
    assert_eq!(
        events[3],
        AdapterEvent::TextDelta(" done".into()),
        "delivery precedes later work: {events:?}"
    );
    assert!(completed(&events));
}

#[tokio::test]
async fn a_completed_end_waits_for_an_enqueued_steer_and_its_execution() {
    let fake = fake("held-steer-turn");
    let only = steer("also say steered");

    let (events, _) = steered(&fake, fast_timeouts(), std::slice::from_ref(&only)).await;

    assert_eq!(delivered(&events), [only.command_id]);
    assert_eq!(text_of(&events), " steered");
    assert!(completed(&events));
    assert!(fake.calls("DELETE", &inbox_path(&only)).is_empty());
}

#[tokio::test]
async fn an_enqueued_steer_is_never_delivered_and_the_held_end_gives_up() {
    let fake = fake("stuck-steer-turn");
    let only = steer("never taken");

    let (events, waited) = steered(
        &fake,
        hold(Duration::from_secs(1)),
        std::slice::from_ref(&only),
    )
    .await;

    assert!(delivered(&events).is_empty(), "{events:?}");
    assert_eq!(text_of(&events), " on");
    assert!(completed(&events));
    assert!(waited >= Duration::from_millis(900), "held only {waited:?}");
    assert_eq!(
        fake.calls("DELETE", &inbox_path(&only)).len(),
        1,
        "a stranded steer is taken back"
    );
}

#[tokio::test]
async fn a_cancelled_steer_is_not_delivered_and_releases_the_end() {
    let fake = fake("cancel-steer-turn");
    let only = steer("cancelled");

    let (events, waited) = steered(
        &fake,
        hold(Duration::from_secs(20)),
        std::slice::from_ref(&only),
    )
    .await;

    assert!(delivered(&events).is_empty(), "{events:?}");
    assert!(completed(&events));
    assert!(waited < Duration::from_secs(10), "end held for {waited:?}");
    assert!(fake.calls("DELETE", &inbox_path(&only)).is_empty());
}

#[tokio::test]
async fn a_refused_steer_is_not_delivered_and_never_blocks_the_turn() {
    let fake = fake_with("stuck-steer-turn", json!({"steer": "reject"}));

    let (events, waited) = steered(&fake, hold(Duration::from_secs(20)), &[steer("no")]).await;

    assert_eq!(steer_bodies(&fake).len(), 1, "never resent");
    assert!(delivered(&events).is_empty(), "{events:?}");
    assert_eq!(text_of(&events), " on");
    assert!(completed(&events));
    assert!(waited < Duration::from_secs(10), "end held for {waited:?}");
}

fn inbox_path(steer: &SteerInput) -> String {
    format!(
        "/api/session/ses_fake1/inbox/{}",
        inbox(steer).replace(':', "%3A")
    )
}
