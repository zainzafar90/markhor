use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};
use tokio::sync::oneshot;

use crate::fake_claude::{collect, ended, fast_timeouts};
use crate::warm::{next_turn, run, spawns, warm_request};
use crate::warm_mode::{wait_marker, waking};

#[tokio::test]
async fn stop_during_retirement_refresh_never_spawns_a_replacement() {
    let fake = waking(false);
    let replacements = Arc::new(AtomicUsize::new(0));
    let observed = replacements.clone();
    let adapter = fake
        .adapter(fast_timeouts())
        .with_process_owner(Arc::new(move |_, _| {
            observed.fetch_add(1, Ordering::SeqCst);

            let (sender, receiver) = oneshot::channel();

            sender.send(Ok(())).unwrap();

            receiver
        }));
    let first = warm_request(&fake);

    run(&adapter, first.clone()).await;
    wait_marker(&fake, "wake-started").await;

    let lock = fake.config.join(".oauth_refresh.lock");

    std::fs::create_dir(&lock).unwrap();
    std::fs::write(fake.log.join("wake-continue"), "continue").unwrap();
    wait_marker(&fake, "wake-finished").await;
    tokio::time::sleep(Duration::from_millis(100)).await;

    let mut handle = adapter
        .start_turn(next_turn(&first, "Second prompt"))
        .unwrap();

    tokio::time::sleep(Duration::from_millis(100)).await;
    handle.request_interrupt();
    std::fs::remove_dir(lock).unwrap();

    let events = collect(&mut handle).await;

    assert_eq!(
        replacements.load(Ordering::SeqCst),
        0,
        "stop started a replacement writer"
    );
    assert_eq!(spawns(&fake), 1, "stop started a replacement writer");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            ..
        }
    ));
    assert!(!fake.logged("stdin").contains("Second prompt"));
}
