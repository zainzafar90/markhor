use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus, TurnHandle};
use tokio::sync::{mpsc, oneshot};

use crate::fake_claude::{FakeClaude, collect, ended, fast_timeouts, group_gone};
use crate::warm::{next_turn, run, warm_request};
use crate::warm_mode::{finish_wake, wait_marker, waking};

type Ack = oneshot::Sender<Result<(), String>>;

/* an idle mode drift starts an owned replacement and asks its owner */
async fn drift_until_owner_is_asked(fake: &FakeClaude) -> (TurnHandle, Ack) {
    let (asked, mut requests) = mpsc::unbounded_channel();
    let adapter = fake
        .adapter(fast_timeouts())
        .with_process_owner(Arc::new(move |_, _| {
            let (ack, receiver) = oneshot::channel();

            asked.send(ack).unwrap();

            receiver
        }));
    let first = warm_request(fake);

    run(&adapter, first.clone()).await;
    wait_marker(fake, "wake-started").await;

    let lock = fake.config.join(".oauth_refresh.lock");

    std::fs::create_dir(&lock).unwrap();
    finish_wake(fake);
    wait_marker(fake, "wake-finished").await;
    tokio::time::sleep(Duration::from_millis(100)).await;

    let handle = adapter
        .start_turn(next_turn(&first, "Second prompt"))
        .unwrap();

    tokio::time::sleep(Duration::from_millis(200)).await;
    std::fs::remove_dir(&lock).unwrap();

    let ack = tokio::time::timeout(Duration::from_secs(5), requests.recv())
        .await
        .unwrap()
        .unwrap();

    (handle, ack)
}

#[tokio::test]
async fn rejected_ownership_kills_the_replacement_without_sending_its_prompt() {
    let fake = waking(false);
    let (mut handle, acknowledge) = drift_until_owner_is_asked(&fake).await;

    acknowledge
        .send(Err("ownership commit refused".into()))
        .unwrap();

    let events = collect(&mut handle).await;

    assert!(
        matches!(ended(&events), AdapterEvent::Ended { status: TurnEndStatus::Failed, error: Some(error) }
        if error.contains("ownership commit refused"))
    );
    assert_eq!(fake.logged("stdin").lines().count(), 1);

    let pid = fake
        .logged("spawns")
        .lines()
        .last()
        .unwrap()
        .parse()
        .unwrap();

    assert!(group_gone(pid).await);
}

#[tokio::test]
async fn cancellation_while_ownership_is_pending_never_sends_the_replacement_prompt() {
    let fake = waking(false);
    let (mut handle, acknowledge) = drift_until_owner_is_asked(&fake).await;

    handle.request_interrupt();
    acknowledge.send(Ok(())).unwrap();

    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            ..
        }
    ));
    assert_eq!(fake.logged("stdin").lines().count(), 1);
}
