use std::time::Instant;

use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};

use crate::fake_cursor::{collect, ended, fake, fast_timeouts, group_gone, process_gone, wait_for};

const INTERRUPTED: AdapterEvent = AdapterEvent::Ended {
    status: TurnEndStatus::Interrupted,
    error: None,
};

fn text(event: &AdapterEvent) -> bool {
    matches!(event, AdapterEvent::TextDelta(_))
}

#[tokio::test]
async fn stop_sends_the_native_interrupt_and_ends_interrupted() {
    let fake = fake("interrupt", "mid-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, text).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), INTERRUPTED);
    assert!(group_gone(fake.logged_pid("pid")).await);
}

#[tokio::test]
async fn an_ignored_interrupt_escalates_and_kills_the_grandchild() {
    let fake = fake("stubborn", "mid-turn.jsonl");
    let timeouts = fast_timeouts();
    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for(&mut handle, text).await;

    let asked = Instant::now();

    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(asked.elapsed() >= timeouts.interrupt_grace + timeouts.kill_grace);
    assert_eq!(*ended(&events), INTERRUPTED);
    assert!(group_gone(fake.logged_pid("pid")).await, "group survived");
    assert!(
        process_gone(fake.logged_pid("grandchild")).await,
        "grandchild survived"
    );
}

#[tokio::test]
async fn interrupt_escalates_while_the_consumer_is_not_reading() {
    let fake = fake("flood", "mid-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    while !fake.log.join("pid").exists() {
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }

    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    handle.request_interrupt();

    assert!(
        group_gone(fake.logged_pid("pid")).await,
        "a full event buffer blocked the interrupt"
    );
    assert_eq!(*ended(&collect(&mut handle).await), INTERRUPTED);
}

#[tokio::test]
async fn dropping_the_handle_kills_the_group() {
    let fake = fake("stubborn", "mid-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, text).await;

    while !fake.log.join("grandchild").exists() {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }

    drop(handle);

    assert!(group_gone(fake.logged_pid("pid")).await);
    assert!(process_gone(fake.logged_pid("grandchild")).await);
}

#[tokio::test]
async fn shutting_the_adapter_down_stops_a_live_turn() {
    let fake = fake("stubborn", "mid-turn.jsonl");
    let (adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, text).await;
    drop(adapter);

    assert!(group_gone(fake.logged_pid("pid")).await);
    assert!(matches!(
        ended(&collect(&mut handle).await),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            ..
        }
    ));
}
