use std::time::Instant;

use crate::fake_claude::{
    collect, ended, fake, fast_timeouts, group_gone, process_gone, wait_for_session,
};
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};

#[tokio::test]
async fn interrupt_sends_the_control_request_and_ends_interrupted() {
    let fake = fake("interrupt", "mid-stream.jsonl");
    let request = fake.request(false, None);
    let run_id = request.run_id;

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    wait_for_session(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );

    let stdin = fake.logged("stdin");
    let control: serde_json::Value = serde_json::from_str(stdin.lines().nth(1).unwrap()).unwrap();

    assert_eq!(control["type"], "control_request");
    assert_eq!(control["request"]["subtype"], "interrupt");
    assert_eq!(control["request_id"], format!("markhor-interrupt-{run_id}"));
}

#[tokio::test]
async fn ignored_interrupt_escalates_and_kills_the_grandchild() {
    let fake = fake("stubborn", "mid-stream.jsonl");
    let timeouts = fast_timeouts();

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for_session(&mut handle).await;

    let asked = Instant::now();

    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(asked.elapsed() >= timeouts.interrupt_grace + timeouts.kill_grace);
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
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
    let fake = fake("stubborn", "mid-stream.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_session(&mut handle).await;
    drop(handle);

    assert!(
        group_gone(fake.logged_pid("pid")).await,
        "process group survived"
    );
}

#[tokio::test]
async fn dropping_the_adapter_kills_the_group_and_ends_the_turn() {
    let fake = fake("stubborn", "mid-stream.jsonl");
    let adapter = fake.adapter(fast_timeouts());

    let mut handle = adapter.start_turn(fake.request(false, None)).unwrap();

    wait_for_session(&mut handle).await;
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
