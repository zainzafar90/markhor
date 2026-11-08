use std::time::{Duration, Instant};

use markhor_adapter_pi::PiAdapter;
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::ids::RunId;
use markhor_contract::usage::TokenCounts;

use crate::fake_pi::{
    FakePi, collect, ended, fake, fast_timeouts, fixtures, group_gone, process_gone, wait_for,
};

pub const COMPLETED: AdapterEvent = AdapterEvent::Ended {
    status: TurnEndStatus::Completed,
    error: None,
};

pub type Turn = (Option<u32>, Vec<AdapterEvent>);

/* the fake reads its env once, at spawn */
pub fn serve(fake: &FakePi, name: &str, frames: &str) {
    let env = fake.cwd.join("fake-pi.env");
    let next = fixtures().join("frames").join(frames);
    let mut text = std::fs::read_to_string(&env).unwrap();

    text.push_str(&format!("{name}='{}'\n", next.display()));
    std::fs::write(env, text).unwrap();
}

pub fn chat_request(fake: &FakePi, keep_warm: bool) -> TurnRequest {
    TurnRequest {
        keep_warm,
        ..fake.request(false, None)
    }
}

pub fn follow_up(first: &TurnRequest) -> TurnRequest {
    TurnRequest {
        run_id: RunId::new_v7(),
        text: "Again".to_owned(),
        images: Vec::new(),
        ..first.clone()
    }
}

pub async fn turn(adapter: &PiAdapter, request: TurnRequest) -> Turn {
    let mut handle = adapter.start_turn(request).unwrap();
    let events = collect(&mut handle).await;

    (handle.process_group, events)
}

async fn two_turns(fake: &FakePi, keep_warm: bool) -> (PiAdapter, TurnRequest, [Turn; 2]) {
    serve(fake, "FAKE_PI_NEXT_FRAMES", "second-turn.jsonl");

    let adapter = fake.adapter(fast_timeouts());
    let first = chat_request(fake, keep_warm);
    let one = turn(&adapter, first.clone()).await;
    let two = turn(&adapter, follow_up(&first)).await;

    (adapter, first, [one, two])
}

pub fn parked_then_completed(events: &[AdapterEvent]) -> bool {
    ended(events) == &COMPLETED && events[events.len() - 2] == AdapterEvent::Parked
}

pub fn spawns(fake: &FakePi) -> usize {
    fake.logged("spawns").lines().count()
}

#[tokio::test]
async fn a_warm_chat_sends_its_next_prompt_to_the_live_pi_without_a_spawn() {
    let fake = fake("turn", "text-turn.jsonl");
    let (adapter, first, [one, two]) = two_turns(&fake, true).await;

    assert!(parked_then_completed(&one.1), "{:?}", one.1);
    assert!(parked_then_completed(&two.1), "{:?}", two.1);
    assert_eq!(two.0, one.0, "same process group");
    assert_eq!(spawns(&fake), 1);
    assert_eq!(
        fake.sent()
            .iter()
            .map(|line| &line["type"])
            .collect::<Vec<_>>(),
        ["get_state", "prompt", "get_session_stats"].repeat(2)
    );
    assert_eq!(fake.sent()[4]["message"], "Again");
    assert_eq!(adapter.warm_chats(), [first.conversation_id]);
}

#[tokio::test]
async fn a_warm_turn_reports_only_its_own_message_usage() {
    let fake = fake("turn", "text-turn.jsonl");
    let (_adapter, _first, [_, (_, events)]) = two_turns(&fake, true).await;

    let run = events.iter().find_map(|event| match event {
        AdapterEvent::Usage(usage) => Some(usage.run),
        _ => None,
    });

    assert_eq!(
        run,
        Some(Some(TokenCounts {
            uncached_input_tokens: 3,
            cache_read_tokens: Some(7),
            cache_write_tokens: Some(0),
            cache_write_5m_tokens: None,
            cache_write_1h_tokens: None,
            output_tokens: 2,
            reported_cost_usd: Some(0.002),
        }))
    );
}

#[tokio::test]
async fn without_keep_warm_a_turn_never_parks_and_its_pi_exits() {
    let fake = fake("turn", "text-turn.jsonl");
    let (adapter, _first, [one, two]) = two_turns(&fake, false).await;

    for (_, events) in [&one, &two] {
        assert_eq!(*ended(events), COMPLETED);
        assert!(!events.contains(&AdapterEvent::Parked), "{events:?}");
    }

    assert_eq!(spawns(&fake), 2);
    assert!(group_gone(i32::try_from(one.0.unwrap()).unwrap()).await);
    assert!(adapter.warm_chats().is_empty());
}

#[tokio::test]
async fn an_interrupted_turn_ends_its_pi_instead_of_parking() {
    let fake = fake("interrupt", "mid-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let mut handle = adapter.start_turn(chat_request(&fake, true)).unwrap();

    wait_for(&mut handle, |event| {
        matches!(event, AdapterEvent::TextDelta(_))
    })
    .await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(!events.contains(&AdapterEvent::Parked), "{events:?}");
    assert!(group_gone(fake.logged_pid("pid")).await);
    assert!(adapter.warm_chats().is_empty());
}

async fn park_one(fake: &FakePi) -> (PiAdapter, TurnRequest, i32) {
    let adapter = fake.adapter(fast_timeouts());
    let request = chat_request(fake, true);
    let (_, events) = turn(&adapter, request.clone()).await;

    assert!(parked_then_completed(&events), "{events:?}");

    (adapter, request, fake.logged_pid("pid"))
}

#[tokio::test]
async fn release_warm_ends_the_parked_pi() {
    let fake = fake("turn", "text-turn.jsonl");
    let (adapter, request, pid) = park_one(&fake).await;

    adapter.release_warm(request.conversation_id).await.unwrap();

    assert!(process_gone(pid).await, "released pi survived");
    assert!(adapter.warm_chats().is_empty());
}

#[tokio::test]
async fn dropping_the_adapter_ends_its_parked_pis() {
    let fake = fake("turn", "text-turn.jsonl");
    let (adapter, _request, pid) = park_one(&fake).await;

    drop(adapter);

    assert!(process_gone(pid).await, "parked pi outlived its adapter");
}

#[tokio::test]
async fn a_parked_pi_that_died_is_forgotten_so_the_next_turn_spawns_cold() {
    let fake = fake("turn", "text-turn.jsonl");
    let (adapter, request, pid) = park_one(&fake).await;

    assert_eq!(unsafe { libc::kill(pid, libc::SIGKILL) }, 0);

    let deadline = Instant::now() + Duration::from_secs(5);

    while !adapter.warm_chats().is_empty() && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    assert!(adapter.warm_chats().is_empty(), "a dead pi stayed warm");

    let (group, events) = turn(&adapter, follow_up(&request)).await;

    assert!(parked_then_completed(&events), "{events:?}");
    assert_eq!(spawns(&fake), 2);
    assert_ne!(group, Some(pid.unsigned_abs()));
}
