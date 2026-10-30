use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};

use crate::fake_codex::{FakeCodex, collect, ended, fake, fast_timeouts, fixtures};
use crate::steer::{delivered, steer, steered};

fn pending_fake(pending: &str, active: &str) -> FakeCodex {
    let fake = fake("turn", active);
    let pending = fixtures().join("frames").join(pending);

    fake.set_env("FAKE_CODEX_PENDING_FRAMES", &pending.display().to_string());

    fake
}

#[tokio::test]
async fn held_text_replays_only_the_accepted_turn() {
    let fake = pending_fake("held-text.jsonl", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(!events.contains(&AdapterEvent::TextDelta("stale".into())));
    assert!(events.contains(&AdapterEvent::TextDelta("early".into())));
    assert!(events.contains(&AdapterEvent::TextDelta("Hello".into())));
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn held_usage_cannot_change_the_accepted_turn_baseline() {
    let fake = pending_fake("held-usage.jsonl", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;
    let usage: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::Usage(usage) => Some(usage),
            _ => None,
        })
        .collect();

    assert_eq!(usage.len(), 1);
    assert_eq!(usage[0].run.as_ref().unwrap().uncached_input_tokens, 2739);
}

#[tokio::test]
async fn held_completion_cannot_discard_the_accepted_turns_steer() {
    let fake = pending_fake("held-completion.jsonl", "steer-pending.jsonl");
    let input = steer("also check the tests");
    let events = steered(
        &fake,
        fake.request(false, None),
        std::slice::from_ref(&input),
    )
    .await;

    assert_eq!(delivered(&events), [input.command_id]);
    assert!(events.contains(&AdapterEvent::TextDelta("Steered".into())));
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}
