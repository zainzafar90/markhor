use std::time::Instant;

use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};

use crate::fake_pi::{collect, ended, fake, fast_timeouts, group_gone, process_gone, wait_for};

const INTERRUPTED: AdapterEvent = AdapterEvent::Ended {
    status: TurnEndStatus::Interrupted,
    error: None,
};

fn text(event: &AdapterEvent) -> bool {
    matches!(event, AdapterEvent::TextDelta(_))
}

#[tokio::test]
async fn interrupt_clears_the_queue_then_aborts_natively() {
    let fake = fake("interrupt", "mid-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, text).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), INTERRUPTED);

    let sent: Vec<_> = fake
        .sent()
        .iter()
        .map(|line| line["type"].clone())
        .collect();

    assert_eq!(sent[..4], ["get_state", "prompt", "clear_queue", "abort"]);
    assert!(group_gone(fake.logged_pid("pid")).await);
}

#[tokio::test]
async fn ignored_abort_escalates_and_kills_the_grandchild() {
    let fake = fake("stubborn", "mid-turn.jsonl");
    let timeouts = fast_timeouts();

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for(&mut handle, text).await;

    let asked = Instant::now();

    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(asked.elapsed() >= timeouts.interrupt_grace + timeouts.kill_grace);
    assert_eq!(*ended(&events), INTERRUPTED);
    assert!(
        group_gone(fake.logged_pid("pid")).await,
        "process group survived"
    );
    assert!(
        process_gone(fake.logged_pid("grandchild")).await,
        "grandchild survived"
    );
}

#[tokio::test]
async fn interrupt_escalates_while_the_consumer_is_not_reading() {
    let fake = fake("flood", "mid-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    while !fake.log.join("stdin").exists() || !fake.logged("stdin").contains("\"prompt\"") {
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
    drop(handle);

    assert!(
        group_gone(fake.logged_pid("pid")).await,
        "process group survived"
    );
}

#[tokio::test]
async fn dropping_the_adapter_kills_the_group_and_ends_the_turn() {
    let fake = fake("stubborn", "mid-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());

    let mut handle = adapter.start_turn(fake.request(false, None)).unwrap();

    wait_for(&mut handle, text).await;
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
        "process group survived"
    );
}
