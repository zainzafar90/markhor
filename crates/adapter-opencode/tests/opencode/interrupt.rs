use std::time::{Duration, Instant};

use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};
use serde_json::json;

use crate::fake_opencode::{
    collect, ended, fake, fake_with, fast_timeouts, group_gone, process_gone, wait_for_text,
};

#[tokio::test]
async fn interrupt_calls_the_session_interrupt_endpoint() {
    let fake = fake("interrupt-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_text(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
    assert_eq!(
        fake.calls("POST", "/api/session/ses_fake1/interrupt").len(),
        1
    );
}

#[tokio::test]
async fn ignored_interrupt_still_ends_after_the_grace() {
    let fake = fake("stubborn-turn");
    let timeouts = fast_timeouts();

    let (_adapter, mut handle) = fake.start(timeouts, fake.request());

    wait_for_text(&mut handle).await;

    let asked = Instant::now();

    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(asked.elapsed() >= timeouts.interrupt_grace);
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
    assert_eq!(
        fake.calls("POST", "/api/session/ses_fake1/interrupt").len(),
        1
    );
}

async fn stopped(extra: serde_json::Value) -> (Vec<AdapterEvent>, usize) {
    stopped_in("stubborn-turn", extra).await
}

async fn stopped_in(scenario: &str, extra: serde_json::Value) -> (Vec<AdapterEvent>, usize) {
    let fake = fake_with(scenario, extra);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_text(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;
    let sent = fake.calls("POST", "/api/session/ses_fake1/interrupt").len();

    (events, sent)
}

fn status(events: &[AdapterEvent]) -> TurnEndStatus {
    match ended(events) {
        AdapterEvent::Ended { status, .. } => *status,
        other => panic!("not an end: {other:?}"),
    }
}

#[tokio::test]
async fn a_stop_during_an_unanswered_prompt_still_interrupts_natively() {
    let (events, sent) = stopped(json!({"prompt_reply_delay": 3.0})).await;

    assert_eq!(sent, 1, "Interrupted needs a sent interrupt");
    assert_eq!(status(&events), TurnEndStatus::Interrupted);
}

#[tokio::test]
async fn a_stop_during_a_5xx_prompt_that_opencode_stored_still_interrupts() {
    let extra = json!({"prompt_reply_delay": 1.0, "prompt_failure": "taken"});
    let (events, sent) = stopped_in("stubborn-stored-turn", extra).await;

    assert_eq!(sent, 1, "the stored prompt is running natively");
    assert_eq!(status(&events), TurnEndStatus::Interrupted);
}

#[tokio::test]
async fn a_stop_opencode_does_not_confirm_ends_unknown() {
    let (events, sent) = stopped(json!({"interrupt_result": false})).await;

    assert_eq!(sent, 1);
    assert_eq!(status(&events), TurnEndStatus::Unknown);
}

#[tokio::test]
async fn a_stop_whose_interrupt_never_answers_ends_unknown_within_a_bound() {
    let started = Instant::now();
    let (events, _) = stopped(json!({"interrupt_delay": 30.0})).await;

    assert_eq!(status(&events), TurnEndStatus::Unknown);
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[tokio::test]
async fn dropping_the_adapter_kills_the_server_group_and_grandchild() {
    let fake = fake_with("stubborn-turn", json!({"grandchild": true}));
    let adapter = fake.adapter(fast_timeouts());

    let mut handle = adapter.start_turn(fake.request()).unwrap();

    wait_for_text(&mut handle).await;
    drop(adapter);

    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: Some("adapter shut down".into()),
        }
    );
    assert!(
        group_gone(fake.logged_pid("pid")).await,
        "server group survived"
    );
    assert!(
        process_gone(fake.logged_pid("grandchild")).await,
        "grandchild survived"
    );
}
