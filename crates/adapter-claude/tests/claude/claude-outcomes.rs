use std::time::Duration;

use crate::fake_claude::{collect, ended, fake, fast_timeouts};
use markhor_adapter_claude::Timeouts;
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::EndReason;

/* long silence: only the frames end the turn */
fn patient() -> Timeouts {
    Timeouts {
        init: Duration::from_secs(60),
        silence: Duration::from_secs(60),
        ..fast_timeouts()
    }
}

async fn run(mode: &str, frames: &str) -> Vec<AdapterEvent> {
    let fake = fake(mode, frames);
    let (_adapter, mut handle) = fake.start(patient(), fake.request(false, None));

    collect(&mut handle).await
}

fn reason(events: &[AdapterEvent]) -> Option<EndReason> {
    events.iter().find_map(|event| match event {
        AdapterEvent::EndReason(reason) => Some(*reason),
        _ => None,
    })
}

fn end(events: &[AdapterEvent]) -> (TurnEndStatus, String) {
    match ended(events) {
        AdapterEvent::Ended { status, error } => (*status, error.clone().unwrap_or_default()),
        _ => unreachable!(),
    }
}

#[tokio::test]
async fn a_429_result_after_a_rejected_window_is_a_usage_limit_with_its_reset() {
    let events = run("replay", "usage-limit-rejected.jsonl").await;

    assert_eq!(reason(&events), Some(EndReason::UsageLimit));
    assert_eq!(
        end(&events),
        (
            TurnEndStatus::Failed,
            "Claude usage limit reached. It resets at 2026-10-24T12:00:00Z.".to_owned()
        )
    );
}

#[tokio::test]
async fn a_529_success_envelope_is_overloaded_not_completed() {
    let events = run("replay", "overloaded-result.jsonl").await;

    assert_eq!(reason(&events), Some(EndReason::Overloaded));
    assert_eq!(end(&events).0, TurnEndStatus::Failed);
}

#[tokio::test]
async fn an_image_error_in_a_success_envelope_fails_instead_of_advancing_the_queue() {
    let events = run("replay", "image-error-result.jsonl").await;

    assert_eq!(end(&events).0, TurnEndStatus::Failed);
}

#[tokio::test]
async fn prompt_too_long_is_a_full_context() {
    let events = run("replay", "context-full-result.jsonl").await;

    assert_eq!(reason(&events), Some(EndReason::ContextFull));
    assert_eq!(end(&events).0, TurnEndStatus::Failed);
}

#[tokio::test]
async fn an_aborted_stream_is_interrupted_even_without_is_error() {
    let events = run("replay", "aborted-result.jsonl").await;

    assert_eq!(reason(&events), Some(EndReason::Aborted));
    assert_eq!(end(&events).0, TurnEndStatus::Interrupted);
}

#[tokio::test]
async fn null_usage_errors_and_a_lone_surrogate_still_end_the_turn_completed() {
    let events = run("linger", "null-result.jsonl").await;

    assert_eq!(end(&events), (TurnEndStatus::Completed, String::new()));
    assert!(events.contains(&AdapterEvent::TextDelta("Hi".into())));
}

#[tokio::test]
async fn an_unreadable_result_fails_the_turn_without_waiting_for_the_watchdog() {
    let events = run("linger", "unreadable-result.jsonl").await;

    assert!(events.contains(&AdapterEvent::TextDelta("cut \u{fffd}".into())));
    assert_eq!(
        end(&events),
        (
            TurnEndStatus::Failed,
            "Claude sent an unreadable result".to_owned()
        )
    );
}

#[tokio::test]
async fn a_tool_running_past_the_silence_limit_is_not_killed() {
    let fake = fake("replay", "slow-tool.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_secs(1),
        ..fast_timeouts()
    };
    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));
    let events = collect(&mut handle).await;

    assert_eq!(end(&events), (TurnEndStatus::Completed, String::new()));
}
