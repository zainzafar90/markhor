use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::agent_mcp::{McpAttach, McpToken, TurnSpawn};

use crate::fake_claude::{collect, fake, fast_timeouts, fixtures, group_gone};
use crate::warm::{next_turn, parked_then_completed, run, spawns, warm_request};

fn running(pid: i32) -> bool {
    unsafe { libc::kill(pid, 0) == 0 }
}

#[tokio::test]
async fn a_cold_turn_with_background_work_parks_so_the_work_keeps_running() {
    let fake = fake("warm", "background-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let request = fake.request(false, None);
    let chat = request.conversation_id;

    let (_, events) = run(&adapter, request).await;

    assert!(parked_then_completed(&events), "{events:?}");
    assert_eq!(adapter.warm_chats(), vec![chat]);
    assert!(
        adapter
            .warm_activity(chat)
            .is_some_and(|activity| activity.busy)
    );

    tokio::time::sleep(Duration::from_millis(300)).await;

    let pid = fake.logged_pid("pid");

    assert!(running(pid), "background work was killed at turn end");

    adapter.release_warm(chat).await.unwrap();

    assert!(group_gone(pid).await, "release left the process running");
}

#[tokio::test]
async fn a_turn_end_waits_out_a_login_refresh_before_closing_the_cli() {
    let fake = fake("warm", "text-turn.jsonl");
    let lock = fake.config.join(".oauth_refresh.lock");

    std::fs::create_dir(&lock).unwrap();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let ended_early = tokio::time::timeout(Duration::from_millis(800), async {
        while let Some(event) = handle.events.recv().await {
            if matches!(event, AdapterEvent::Ended { .. }) {
                return;
            }
        }
    })
    .await;

    assert!(ended_early.is_err(), "the CLI was closed mid-refresh");
    assert!(running(fake.logged_pid("pid")));

    std::fs::remove_dir(&lock).unwrap();

    let rest = collect(&mut handle).await;

    assert_eq!(
        rest.last(),
        Some(&AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        })
    );
}

#[tokio::test]
async fn a_wake_turn_that_switches_plan_mode_while_parked_is_never_reused() {
    let fake = fake("warm-wake", "text-turn.jsonl");
    let wake = fixtures().join("frames").join("wake-plan.jsonl");

    fake.env("FAKE_CLAUDE_WAKE", &wake.display().to_string());

    let adapter = fake
        .adapter(fast_timeouts())
        .with_process_owner(std::sync::Arc::new(|_, _| {
            let (sender, receiver) = tokio::sync::oneshot::channel();

            sender.send(Ok(())).unwrap();

            receiver
        }));
    let first = warm_request(&fake);

    run(&adapter, first.clone()).await;
    tokio::time::sleep(Duration::from_millis(600)).await;

    assert!(
        adapter.warm_chats() == vec![first.conversation_id],
        "a drifted process loses retirement ownership"
    );

    let (_, events) = run(&adapter, next_turn(&first, "Second prompt")).await;

    assert!(parked_then_completed(&events), "{events:?}");
    assert_eq!(spawns(&fake), 2, "the drifted process was reused");
}

fn credentialed(mut request: TurnRequest) -> TurnRequest {
    request.spawn = TurnSpawn {
        mcp: Some(McpAttach {
            url: "http://127.0.0.1:4455/mcp".to_owned(),
            token: McpToken::new("zmcp_first-run".to_owned()),
            read_only_tools: Vec::new(),
            own_mcp: false,
        }),
        ..TurnSpawn::default()
    };

    request
}

fn mcp_config_path(fake: &crate::fake_claude::FakeClaude) -> String {
    let args = fake.logged("args");
    let mut lines = args.lines();

    lines.find(|line| *line == "--mcp-config");

    lines.next().expect("a config path").to_owned()
}

#[tokio::test]
async fn an_idle_parked_agent_holding_a_run_credential_is_reused() {
    let fake = fake("warm", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let first = credentialed(warm_request(&fake));
    let (_, events) = run(&adapter, first.clone()).await;

    assert!(parked_then_completed(&events), "{events:?}");

    let config = mcp_config_path(&fake);

    run(&adapter, next_turn(&first, "Second prompt")).await;

    assert_eq!(spawns(&fake), 1, "a credentialed agent restarted cold");
    assert!(
        std::fs::read_to_string(&config).is_ok_and(|text| text.contains("zmcp_first-run")),
        "the reused agent lost its token file"
    );
}

#[tokio::test]
async fn a_busy_parked_agent_holding_a_run_credential_takes_the_next_turn() {
    let fake = fake("warm", "background-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let first = credentialed(fake.request(false, None));
    let chat = first.conversation_id;
    let (_, events) = run(&adapter, first.clone()).await;

    assert!(parked_then_completed(&events), "{events:?}");

    let next = next_turn(&first, "Second prompt");
    let pid = fake.logged_pid("pid");

    adapter.validate_turn(&next).unwrap();
    adapter.start_turn(next).unwrap();

    assert_eq!(spawns(&fake), 1);
    assert!(running(pid), "the reuse killed the background work");

    adapter.release_warm(chat).await.unwrap();

    assert!(group_gone(pid).await);
}
