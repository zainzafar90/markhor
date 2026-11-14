use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::agent_mcp::{McpAttach, McpToken};
use tokio::sync::{mpsc, oneshot};

use crate::fake_claude::{FakeClaude, collect, ended, fake, fast_timeouts, fixtures, group_gone};
use crate::warm::{next_turn, parked_then_completed, run, spawns, warm_request};

pub(crate) fn waking(busy: bool) -> FakeClaude {
    let mut fake = fake("warm", "text-turn.jsonl");

    fake.binary = fixtures().join("warm-mode-wake.sh");

    if busy {
        fake.env("FAKE_CLAUDE_WAKE_BUSY", "1");
    }

    fake
}

pub(crate) async fn wait_marker(fake: &FakeClaude, marker: &str) {
    tokio::time::timeout(Duration::from_secs(5), async {
        while !fake.log.join(marker).exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
}

pub(crate) fn finish_wake(fake: &FakeClaude) {
    std::fs::write(fake.log.join("wake-continue"), "continue").unwrap();
}

fn assert_failed(events: &[AdapterEvent]) {
    assert!(
        matches!(
            ended(events),
            AdapterEvent::Ended {
                status: TurnEndStatus::Failed,
                ..
            }
        ),
        "{events:?}"
    );
}

#[tokio::test]
async fn claimed_wake_mode_change_cannot_admit_a_prompt_or_kill_background_work() {
    let fake = waking(true);
    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);

    run(&adapter, first.clone()).await;
    wait_marker(&fake, "wake-started").await;
    tokio::time::sleep(Duration::from_millis(50)).await;

    let mut handle = adapter
        .start_turn(next_turn(&first, "Second prompt"))
        .unwrap();

    tokio::time::sleep(Duration::from_millis(100)).await;
    finish_wake(&fake);

    let events = collect(&mut handle).await;

    assert_failed(&events);
    assert!(
        events.contains(&AdapterEvent::Parked),
        "background ownership was not reported"
    );
    assert_eq!(
        fake.logged("stdin").lines().count(),
        1,
        "prompt escaped mode validation"
    );
    assert_eq!(adapter.warm_chats(), vec![first.conversation_id]);
    assert!(adapter.warm_activity(first.conversation_id).unwrap().busy);
    assert_eq!(unsafe { libc::kill(fake.logged_pid("pid"), 0) }, 0);

    adapter.release_warm(first.conversation_id).await.unwrap();
}

#[tokio::test]
async fn listing_a_drifted_busy_process_keeps_ownership_and_refuses_replacement() {
    let fake = waking(true);
    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);

    run(&adapter, first.clone()).await;
    wait_marker(&fake, "wake-started").await;
    finish_wake(&fake);
    wait_marker(&fake, "wake-finished").await;
    tokio::time::sleep(Duration::from_millis(100)).await;

    assert_eq!(adapter.warm_chats(), vec![first.conversation_id]);

    let (_, events) = run(&adapter, next_turn(&first, "Second prompt")).await;

    assert_failed(&events);
    assert_eq!(spawns(&fake), 1);
    assert_eq!(unsafe { libc::kill(fake.logged_pid("pid"), 0) }, 0);

    adapter.release_warm(first.conversation_id).await.unwrap();
}

#[tokio::test]
async fn stop_while_waiting_for_a_wake_never_sends_the_queued_prompt() {
    let fake = waking(false);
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

    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            ..
        }
    ));
    assert!(!fake.logged("stdin").contains("Second prompt"));
    assert!(group_gone(fake.logged_pid("pid")).await);
}

#[tokio::test]
async fn idle_mode_drift_joins_retirement_before_owned_replacement_admits_a_prompt() {
    let fake = waking(false);
    let (asked, mut requests) = mpsc::unbounded_channel();
    let adapter = fake
        .adapter(fast_timeouts())
        .with_process_owner(Arc::new(move |_, group| {
            let (sender, receiver) = oneshot::channel();

            asked.send((group, sender)).unwrap();

            receiver
        }));
    let first = warm_request(&fake);

    run(&adapter, first.clone()).await;
    wait_marker(&fake, "wake-started").await;

    let old = fake.logged_pid("pid");
    let lock = fake.config.join(".oauth_refresh.lock");

    std::fs::create_dir(&lock).unwrap();
    finish_wake(&fake);
    wait_marker(&fake, "wake-finished").await;
    tokio::time::sleep(Duration::from_millis(100)).await;

    let mut handle = adapter
        .start_turn(next_turn(&first, "Second prompt"))
        .unwrap();

    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(
        spawns(&fake),
        1,
        "replacement overlapped unsettled retirement"
    );
    std::fs::remove_dir(&lock).unwrap();

    let (group, acknowledge) = tokio::time::timeout(Duration::from_secs(5), requests.recv())
        .await
        .unwrap()
        .unwrap();

    assert_ne!(group, u32::try_from(old).unwrap());
    assert!(group_gone(old).await, "old writer survived replacement");
    assert_eq!(
        fake.logged("stdin").lines().count(),
        1,
        "prompt preceded ownership"
    );
    acknowledge.send(Ok(())).unwrap();

    let events = collect(&mut handle).await;

    assert!(parked_then_completed(&events), "{events:?}");
    assert_eq!(spawns(&fake), 2);

    adapter.release_warm(first.conversation_id).await.unwrap();
}

#[tokio::test]
async fn a_replacement_launches_with_the_parked_process_token() {
    let fake = waking(false);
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

    let second = credentialed(next_turn(&first, "Second prompt"), "zmcp_second-run");
    let (_, events) = run(&adapter, second).await;

    assert!(parked_then_completed(&events), "{events:?}");
    assert_eq!(spawns(&fake), 2);

    let args = fake.logged("args");
    let mut lines = args.lines();

    lines.find(|line| *line == "--mcp-config");

    let config = std::fs::read_to_string(lines.next().unwrap()).unwrap();

    assert!(config.contains("zmcp_first-run"), "{config}");
    assert!(!config.contains("zmcp_second-run"), "{config}");

    adapter.release_warm(first.conversation_id).await.unwrap();
}

pub(crate) fn credentialed(mut request: TurnRequest, token: &str) -> TurnRequest {
    request.spawn.mcp = Some(McpAttach {
        url: "http://127.0.0.1:4455/mcp".to_owned(),
        token: McpToken::new(token.to_owned()),
        read_only_tools: Vec::new(),
        own_mcp: false,
    });

    request
}
