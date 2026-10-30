use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};

use crate::fake_claude::{collect, ended, fast_timeouts, group_gone};
use crate::warm::{next_turn, run, warm_request};
use crate::warm_mode::{wait_marker, waking};

#[tokio::test]
async fn interrupted_wake_result_never_releases_the_queued_prompt() {
    let fake = waking(false);

    fake.env("FAKE_CLAUDE_WAKE_INTERRUPT_RESULT", "1");

    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);

    run(&adapter, first.clone()).await;
    wait_marker(&fake, "wake-started").await;
    tokio::time::sleep(Duration::from_millis(50)).await;

    let mut handle = adapter
        .start_turn(next_turn(&first, "Second prompt"))
        .unwrap();

    tokio::time::sleep(Duration::from_millis(100)).await;
    handle.request_interrupt();
    wait_marker(&fake, "interrupt-seen").await;

    let events = collect(&mut handle).await;

    assert!(
        !fake.logged("stdin").contains("Second prompt"),
        "{events:?}"
    );
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            ..
        }
    ));
    assert!(group_gone(fake.logged_pid("pid")).await);
}
