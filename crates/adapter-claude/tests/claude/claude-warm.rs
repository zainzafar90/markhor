use std::time::{Duration, Instant};

use markhor_adapter_claude::ClaudeAdapter;
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::ids::RunId;
use serde_json::Value;

use crate::fake_claude::{
    FakeClaude, collect, ended, fake, fast_timeouts, group_gone, wait_for_session,
};

pub fn warm_request(fake: &FakeClaude) -> TurnRequest {
    TurnRequest {
        keep_warm: true,
        cut: None,
        spawn: Default::default(),
        ..fake.request(false, None)
    }
}

pub fn next_turn(first: &TurnRequest, text: &str) -> TurnRequest {
    TurnRequest {
        run_id: RunId::new_v7(),
        text: text.to_owned(),
        images: Vec::new(),
        resume: true,
        ..first.clone()
    }
}

pub fn parked_then_completed(events: &[AdapterEvent]) -> bool {
    let completed = AdapterEvent::Ended {
        status: TurnEndStatus::Completed,
        error: None,
    };

    *ended(events) == completed && events.iter().rev().nth(1) == Some(&AdapterEvent::Parked)
}

pub fn spawns(fake: &FakeClaude) -> usize {
    fake.logged("spawns").lines().count()
}

pub async fn run(
    adapter: &ClaudeAdapter,
    request: TurnRequest,
) -> (Option<u32>, Vec<AdapterEvent>) {
    let mut handle = adapter.start_turn(request).unwrap();
    let events = collect(&mut handle).await;

    let events = events
        .into_iter()
        .filter(|event| !matches!(event, AdapterEvent::McpSnapshot(_)))
        .collect();

    (handle.process_group, events)
}

async fn warm_chats_empty(adapter: &ClaudeAdapter) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);

    while Instant::now() < deadline {
        if adapter.warm_chats().is_empty() {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

#[tokio::test]
async fn a_warm_chat_reuses_its_parked_process_so_the_next_turn_skips_a_spawn() {
    let fake = fake("warm", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);

    let (first_group, first_events) = run(&adapter, first.clone()).await;

    assert!(parked_then_completed(&first_events), "{first_events:?}");
    assert_eq!(adapter.warm_chats(), vec![first.conversation_id]);

    let (second_group, second_events) = run(&adapter, next_turn(&first, "Second prompt")).await;

    assert_eq!(
        second_events, first_events,
        "per-turn state must start fresh"
    );
    assert_eq!(second_group, first_group);
    assert_eq!(spawns(&fake), 1);

    let stdin = fake.logged("stdin");
    let prompts: Vec<Value> = stdin
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();

    assert_eq!(prompts.len(), 2);
    assert_eq!(prompts[1]["type"], "user");
    assert_eq!(prompts[1]["message"]["content"], "Second prompt");
}

#[tokio::test]
async fn a_turn_without_keep_warm_closes_stdin_so_its_process_exits_unparked() {
    let fake = fake("warm", "text-turn.jsonl");

    let (adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(!events.contains(&AdapterEvent::Parked), "{events:?}");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
    assert!(adapter.warm_chats().is_empty());
    assert!(group_gone(fake.logged_pid("pid")).await, "process survived");
}

#[tokio::test]
async fn an_interrupted_turn_is_not_parked_so_its_process_ends() {
    let fake = fake("warm", "mid-stream.jsonl");

    let (adapter, mut handle) = fake.start(fast_timeouts(), warm_request(&fake));

    wait_for_session(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(!events.contains(&AdapterEvent::Parked), "{events:?}");
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
    assert!(adapter.warm_chats().is_empty());
    assert!(group_gone(fake.logged_pid("pid")).await, "process survived");
}

#[tokio::test]
async fn releasing_a_warm_chat_ends_its_parked_process() {
    let fake = fake("warm", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let request = warm_request(&fake);
    let conversation = request.conversation_id;

    let (_, events) = run(&adapter, request).await;

    assert!(parked_then_completed(&events), "{events:?}");

    adapter.release_warm(conversation).await.unwrap();

    assert!(adapter.warm_chats().is_empty());
    assert!(group_gone(fake.logged_pid("pid")).await, "process survived");
}

#[tokio::test]
async fn a_parked_process_that_died_leaves_warm_chats_and_the_next_turn_spawns_cold() {
    let fake = fake("warm", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);

    let (first_group, _) = run(&adapter, first.clone()).await;

    unsafe { libc::kill(fake.logged_pid("pid"), libc::SIGKILL) };

    assert!(warm_chats_empty(&adapter).await, "dead process still warm");

    let (second_group, events) = run(&adapter, next_turn(&first, "After death")).await;

    assert!(parked_then_completed(&events), "{events:?}");
    assert_ne!(second_group, first_group);
    assert_eq!(spawns(&fake), 2);
}

#[tokio::test]
async fn dropping_the_adapter_ends_its_parked_processes() {
    let fake = fake("warm", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());

    let (_, events) = run(&adapter, warm_request(&fake)).await;

    assert!(parked_then_completed(&events), "{events:?}");

    drop(adapter);

    assert!(group_gone(fake.logged_pid("pid")).await, "process survived");
}
