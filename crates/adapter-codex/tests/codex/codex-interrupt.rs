use std::time::Instant;

use serde_json::json;

use crate::fake_codex::{
    FAKE_THREAD, collect, ended, fake, fast_timeouts, group_gone, process_gone, wait_for_text,
};
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};

const INTERRUPTED: AdapterEvent = AdapterEvent::Ended {
    status: TurnEndStatus::Interrupted,
    error: None,
};

#[tokio::test]
async fn interrupt_sends_turn_interrupt_and_ends_interrupted() {
    let fake = fake("interrupt", "mid-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_text(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), INTERRUPTED);

    let sent = fake.sent();
    let interrupt = sent.last().unwrap();

    assert_eq!(interrupt["method"], "turn/interrupt");
    assert_eq!(
        interrupt["params"],
        json!({ "threadId": FAKE_THREAD, "turnId": "turn-1" })
    );
}

#[tokio::test]
async fn ignored_interrupt_escalates_and_kills_the_grandchild() {
    let fake = fake("stubborn", "mid-turn.jsonl");
    let timeouts = fast_timeouts();

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for_text(&mut handle).await;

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
async fn dropping_the_handle_kills_the_group() {
    let fake = fake("stubborn", "mid-turn.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_text(&mut handle).await;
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
        "process group survived"
    );
}
