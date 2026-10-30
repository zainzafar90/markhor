use std::time::{Duration, Instant};

use markhor_adapter_claude::Timeouts;
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::usage::TokenCounts;

use crate::fake_claude::{collect, ended, fake, fast_timeouts};
use crate::steer::{delivered, steer, steer_fake, wait_for};

/* the watchdog must not be what ends these */
fn patient() -> Timeouts {
    Timeouts {
        silence: Duration::from_secs(60),
        ..fast_timeouts()
    }
}

fn is_text(event: &AdapterEvent) -> bool {
    matches!(event, AdapterEvent::TextDelta(_))
}

fn completed() -> AdapterEvent {
    AdapterEvent::Ended {
        status: TurnEndStatus::Completed,
        error: None,
    }
}

fn run_counts(events: &[AdapterEvent]) -> Vec<(u64, u64)> {
    events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::Usage(usage) => usage.run,
            _ => None,
        })
        .map(|run: TokenCounts| (run.uncached_input_tokens, run.output_tokens))
        .collect()
}

fn replied(events: &[AdapterEvent]) -> bool {
    events
        .iter()
        .any(|event| *event == AdapterEvent::TextDelta("Steered reply".into()))
}

#[tokio::test]
async fn the_result_a_now_steer_aborts_does_not_end_the_turn_and_its_usage_counts() {
    let fake = steer_fake("steer-turn.jsonl", "abort", 1);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, is_text).await;

    let command_id = steer(&handle, "Actually, do this").await;
    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), completed());
    assert_eq!(delivered(&events), vec![command_id]);
    assert!(replied(&events), "the steered reply belongs to the turn");
    assert_eq!(
        run_counts(&events),
        vec![(43, 21)],
        "one usage, both segments"
    );
}

#[tokio::test]
async fn a_result_while_a_steer_waits_is_held_until_the_steer_starts() {
    let fake = steer_fake("steer-turn.jsonl", "late", 1);
    let (_adapter, mut handle) = fake.start(patient(), fake.request(false, None));

    wait_for(&mut handle, is_text).await;

    let command_id = steer(&handle, "One more thing").await;
    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), completed());
    assert_eq!(delivered(&events), vec![command_id]);
    assert!(replied(&events), "the held result was only a boundary");
    assert_eq!(run_counts(&events), vec![(45, 22)]);
}

#[tokio::test]
async fn a_cancelled_steer_releases_the_held_end_at_once_without_delivery() {
    let fake = steer_fake("steer-turn.jsonl", "cancel", 1);
    let (_adapter, mut handle) = fake.start(patient(), fake.request(false, None));

    wait_for(&mut handle, is_text).await;
    steer(&handle, "Never mind").await;

    let asked = Instant::now();
    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), completed());
    assert!(delivered(&events).is_empty(), "the agent refused it");
    assert!(asked.elapsed() < Duration::from_secs(4), "no settle wait");
    assert_eq!(run_counts(&events), vec![(5, 2)]);
}

#[tokio::test]
async fn a_quiet_agent_releases_the_held_end_and_leaves_the_steer_undelivered() {
    let fake = fake("steer", "steer-turn.jsonl");

    fake.env("FAKE_CLAUDE_STEER", "quiet");

    let request = fake.request(false, None);
    let request = markhor_contract::adapter::TurnRequest {
        keep_warm: true,
        cut: None,
        spawn: Default::default(),
        ..request
    };
    let (_adapter, mut handle) = fake.start(patient(), request);

    wait_for(&mut handle, is_text).await;
    steer(&handle, "Are you there").await;

    let asked = Instant::now();
    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), completed());
    assert!(
        asked.elapsed() >= Duration::from_secs(4),
        "the end was held first"
    );
    assert!(delivered(&events).is_empty(), "never claim unseen delivery");
    assert!(
        !events.contains(&AdapterEvent::Parked),
        "a process holding an unread steer is not parked"
    );
}
