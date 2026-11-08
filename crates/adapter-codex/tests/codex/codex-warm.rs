use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::agent_controls::PlanMode;
use markhor_contract::ids::{ConversationId, NativeSessionId};
use markhor_contract::usage::TokenCounts;
use serde_json::Value;

use crate::fake_codex::{
    FAKE_THREAD, FakeCodex, collect, ended, fake, fast_timeouts, fixtures, process_gone,
};

pub const COMPLETED: AdapterEvent = AdapterEvent::Ended {
    status: TurnEndStatus::Completed,
    error: None,
};

pub fn warm_fake() -> FakeCodex {
    let fake = fake("warm", "text-turn.jsonl");
    let frames = fixtures().join("frames/warm-turn.jsonl");

    fake.set_env("FAKE_CODEX_WARM_FRAMES", &frames.display().to_string());
    fake
}

/* later turns resume the thread the first opened */
pub fn warm_request(
    fake: &FakeCodex,
    chat: ConversationId,
    text: &str,
    first: bool,
) -> TurnRequest {
    let mut request = fake.request(!first, None);

    request.conversation_id = chat;
    request.keep_warm = true;
    request.text = text.to_owned();

    if !first {
        request.native_session_id = NativeSessionId(FAKE_THREAD.into());
    }

    request
}

pub fn spawns(fake: &FakeCodex) -> usize {
    fake.logged("spawns").lines().count()
}

pub fn parked_then_completed(events: &[AdapterEvent]) -> bool {
    events.len() >= 2
        && events[events.len() - 2] == AdapterEvent::Parked
        && *ended(events) == COMPLETED
}

fn methods(fake: &FakeCodex) -> Vec<String> {
    fake.sent()
        .iter()
        .map(|line| line["method"].as_str().unwrap_or("").to_owned())
        .collect()
}

#[tokio::test]
async fn a_warm_chat_reuses_its_process_and_thread_for_the_next_turn() {
    let fake = warm_fake();
    let chat = ConversationId::new_v7();
    let adapter = fake.adapter(fast_timeouts());

    let mut first = adapter
        .start_turn(warm_request(&fake, chat, "Say hello", true))
        .unwrap();
    let first_events = collect(&mut first).await;

    assert!(parked_then_completed(&first_events), "{first_events:?}");
    assert_eq!(adapter.warm_chats(), vec![chat]);

    let mut second = adapter
        .start_turn(warm_request(&fake, chat, "Once more", false))
        .unwrap();
    let second_events = collect(&mut second).await;

    assert!(parked_then_completed(&second_events), "{second_events:?}");
    assert_eq!(second.process_group, first.process_group);
    assert_eq!(spawns(&fake), 1, "a warm turn must not spawn");
    assert_eq!(
        second_events[0],
        AdapterEvent::SessionStarted {
            native_session_id: NativeSessionId(FAKE_THREAD.into()),
            model: "gpt-5.5-codex".into(),
        }
    );
    assert!(second_events.contains(&AdapterEvent::TextDelta("Again".into())));

    let sent = fake.sent();
    let last: &Value = sent.last().unwrap();

    assert_eq!(
        methods(&fake),
        [
            "initialize",
            "initialized",
            "thread/start",
            "turn/start",
            "turn/start"
        ]
    );
    assert_eq!(last["params"]["threadId"], FAKE_THREAD);
    assert_eq!(last["params"]["input"][0]["text"], "Once more");
}

#[tokio::test]
async fn a_warm_turn_reports_only_its_own_tokens_not_the_threads() {
    let fake = warm_fake();
    let chat = ConversationId::new_v7();
    let adapter = fake.adapter(fast_timeouts());

    let mut first = adapter
        .start_turn(warm_request(&fake, chat, "Say hello", true))
        .unwrap();

    collect(&mut first).await;

    let mut second = adapter
        .start_turn(warm_request(&fake, chat, "Once more", false))
        .unwrap();
    let usage = collect(&mut second)
        .await
        .into_iter()
        .find_map(|event| match event {
            AdapterEvent::Usage(usage) => Some(usage),
            _ => None,
        })
        .unwrap();

    assert_eq!(
        usage.run,
        Some(TokenCounts {
            uncached_input_tokens: 1000,
            cache_read_tokens: Some(13000),
            output_tokens: 50,
            ..TokenCounts::default()
        })
    );
    assert_eq!(usage.session.unwrap().output_tokens, 140);
}

#[tokio::test]
async fn without_keep_warm_the_turn_never_parks_and_the_process_exits() {
    let fake = warm_fake();
    let mut request = warm_request(&fake, ConversationId::new_v7(), "Say hello", true);

    request.keep_warm = false;

    let (adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;

    assert!(!events.contains(&AdapterEvent::Parked));
    assert_eq!(*ended(&events), COMPLETED);
    assert!(adapter.warm_chats().is_empty());
    assert!(
        process_gone(fake.logged_pid("pid")).await,
        "process survived"
    );
}

#[tokio::test]
async fn plan_mode_turning_on_reuses_the_warm_process_and_names_plan() {
    let fake = warm_fake();
    let chat = ConversationId::new_v7();
    let adapter = fake.adapter(fast_timeouts());

    let mut first = adapter
        .start_turn(warm_request(&fake, chat, "Say hello", true))
        .unwrap();

    collect(&mut first).await;

    let mut request = warm_request(&fake, chat, "Plan it", false);

    request.controls.plan = PlanMode::On;

    let mut second = adapter.start_turn(request).unwrap();
    let events = collect(&mut second).await;
    let sent = fake.sent();
    let last: &Value = sent.last().unwrap();

    assert!(parked_then_completed(&events), "{events:?}");
    assert_eq!(spawns(&fake), 1, "plan on must not go cold");
    assert_eq!(last["params"]["collaborationMode"]["mode"], "plan");
}
