use std::time::{Duration, Instant};

use markhor_adapter_pi::Timeouts;
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::NoticeKind;

use crate::fake_pi::{collect, ended, fake, fast_timeouts};

fn quick(silence_ms: u64) -> Timeouts {
    Timeouts {
        silence: Duration::from_millis(silence_ms),
        ..fast_timeouts()
    }
}

#[tokio::test]
async fn a_long_running_tool_is_not_mistaken_for_silence() {
    let fake = fake("turn", "tool-wait-turn.jsonl");
    let (_adapter, mut handle) = fake.start(quick(400), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}

#[tokio::test]
async fn a_tool_quiet_for_longer_than_any_silence_multiple_is_not_killed() {
    let fake = fake("turn", "tool-wait-long-turn.jsonl");
    let (_adapter, mut handle) = fake.start(quick(400), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}

#[tokio::test]
async fn provider_retries_show_one_notice_and_the_turn_still_completes() {
    let fake = fake("turn", "retry-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;
    let notices: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::Notice(notice) => Some(notice.clone()),
            _ => None,
        })
        .collect();

    assert_eq!(notices.len(), 1, "{events:?}");
    assert_eq!(notices[0].kind, NoticeKind::Retrying);
    assert!(notices[0].text.contains("529 overloaded"), "{notices:?}");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn endless_retry_chatter_does_not_keep_the_turn_alive() {
    let fake = fake("stubborn", "retry-storm.jsonl");
    let started = Instant::now();
    let (_adapter, mut handle) = fake.start(quick(1000), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("no output for 1s".into()),
        }
    );
    assert!(started.elapsed() < Duration::from_secs(4), "retries ran on");
}

#[tokio::test]
async fn retry_chatter_mixed_with_message_frames_does_not_keep_the_turn_alive() {
    let fake = fake("stubborn", "retry-storm-interleaved.jsonl");
    let started = Instant::now();
    let (_adapter, mut handle) = fake.start(quick(1000), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("no output for 1s".into()),
        }
    );
    assert!(started.elapsed() < Duration::from_secs(4), "retries ran on");
}
