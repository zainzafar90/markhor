use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::Adapter;
use tokio::sync::oneshot;

use crate::fake_claude::fast_timeouts;
use crate::warm::{next_turn, parked_then_completed, run, spawns, warm_request};
use crate::warm_mode::{credentialed, finish_wake, wait_marker, waking};

fn last_spawn_config(args: &str) -> String {
    let mut lines = args.lines();

    lines.find(|line| *line == "--mcp-config");

    std::fs::read_to_string(lines.next().unwrap()).unwrap()
}

#[tokio::test]
async fn a_second_replacement_still_launches_with_the_first_token() {
    let fake = waking(false);

    fake.env("FAKE_CLAUDE_WAKE_AGAIN", "1");

    let adapter = fake
        .adapter(fast_timeouts())
        .with_process_owner(Arc::new(|_, _| {
            let (sender, receiver) = oneshot::channel();

            sender.send(Ok(())).unwrap();

            receiver
        }));
    let first = credentialed(warm_request(&fake), "zmcp_first-run");

    run(&adapter, first.clone()).await;
    wait_marker(&fake, "wake-started").await;
    finish_wake(&fake);
    wait_marker(&fake, "wake-finished").await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    std::fs::remove_file(fake.log.join("wake-finished")).unwrap();

    let second = credentialed(next_turn(&first, "Second prompt"), "zmcp_second-run");
    let (_, events) = run(&adapter, second.clone()).await;

    assert!(parked_then_completed(&events), "{events:?}");
    wait_marker(&fake, "wake-finished").await;
    tokio::time::sleep(Duration::from_millis(100)).await;

    let third = credentialed(next_turn(&second, "Third prompt"), "zmcp_third-run");
    let (_, events) = run(&adapter, third).await;

    assert!(parked_then_completed(&events), "{events:?}");
    assert_eq!(spawns(&fake), 3);

    let config = last_spawn_config(&fake.logged("args"));

    assert!(config.contains("zmcp_first-run"), "{config}");
    assert!(!config.contains("zmcp_second-run"), "{config}");
    assert!(!config.contains("zmcp_third-run"), "{config}");

    adapter.release_warm(first.conversation_id).await.unwrap();
}
