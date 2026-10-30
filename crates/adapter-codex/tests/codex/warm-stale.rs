use std::time::Duration;

use markhor_contract::adapter::{Adapter, AdapterEvent};
use markhor_contract::ids::ConversationId;
use markhor_contract::usage::TokenCounts;

use crate::fake_codex::{FAKE_THREAD, FakeCodex, collect, fake, fast_timeouts, fixtures};
use crate::warm::{parked_then_completed, spawns, warm_request};

fn stale_fake(first: &str, warm: &str) -> FakeCodex {
    let fake = fake("warm", first);
    let frames = fixtures().join("frames").join(warm);

    fake.set_env("FAKE_CODEX_WARM_FRAMES", &frames.display().to_string());
    fake
}

/* the second turn sees only turn-2 */
async fn second_turn_is_its_own(fake: FakeCodex) {
    let chat = ConversationId::new_v7();
    let adapter = fake.adapter(fast_timeouts());
    let mut first = adapter
        .start_turn(warm_request(&fake, chat, "Say hello", true))
        .unwrap();

    collect(&mut first).await;
    tokio::time::sleep(Duration::from_millis(200)).await;

    let mut second = adapter
        .start_turn(warm_request(&fake, chat, "Once more", false))
        .unwrap();
    let events = collect(&mut second).await;
    let usage = events.iter().find_map(|event| match event {
        AdapterEvent::Usage(usage) => Some(usage.clone()),
        _ => None,
    });

    assert!(parked_then_completed(&events), "{events:?}");
    assert!(events.contains(&AdapterEvent::TextDelta("Again".into())));
    assert!(!events.contains(&AdapterEvent::TextDelta("stale".into())));
    assert_eq!(
        usage.and_then(|usage| usage.run),
        Some(TokenCounts {
            uncached_input_tokens: 1000,
            cache_read_tokens: Some(13000),
            output_tokens: 50,
            ..TokenCounts::default()
        })
    );
}

#[tokio::test]
async fn output_after_a_turn_ended_is_drained_while_parked_not_replayed() {
    second_turn_is_its_own(stale_fake("text-turn-late.jsonl", "warm-turn.jsonl")).await;
}

#[tokio::test]
async fn notifications_for_an_earlier_turn_never_reach_or_end_the_new_one() {
    second_turn_is_its_own(stale_fake("text-turn.jsonl", "warm-turn-stale.jsonl")).await;
}

#[tokio::test]
async fn a_background_command_still_open_while_parked_reports_the_agent_busy() {
    let fake = stale_fake("text-turn-late.jsonl", "warm-turn.jsonl");
    let chat = ConversationId::new_v7();
    let adapter = fake.adapter(fast_timeouts());
    let mut first = adapter
        .start_turn(warm_request(&fake, chat, "Say hello", true))
        .unwrap();

    collect(&mut first).await;
    tokio::time::sleep(Duration::from_millis(200)).await;

    let activity = adapter.warm_activity(chat).unwrap();

    assert!(activity.busy, "an open command is background work");
    assert!(activity.last_output.is_some());
}

#[tokio::test]
async fn a_model_or_effort_change_rides_the_next_turn_start_on_the_live_process() {
    let fake = stale_fake("text-turn.jsonl", "warm-turn.jsonl");
    let chat = ConversationId::new_v7();
    let adapter = fake.adapter(fast_timeouts());
    let mut first = adapter
        .start_turn(warm_request(&fake, chat, "Say hello", true))
        .unwrap();

    collect(&mut first).await;

    let mut next = warm_request(&fake, chat, "Once more", false);

    next.model = Some("gpt-5.5".into());
    next.controls.effort = Some("high".into());

    let mut second = adapter.start_turn(next).unwrap();
    let events = collect(&mut second).await;
    let sent = fake.sent();
    let last = sent.last().unwrap();

    assert_eq!(spawns(&fake), 1, "a live change needs no respawn");
    assert_eq!(
        (&last["params"]["model"], &last["params"]["effort"]),
        (&"gpt-5.5".into(), &"high".into())
    );
    assert_eq!(
        events[0],
        AdapterEvent::SessionStarted {
            native_session_id: markhor_contract::ids::NativeSessionId(FAKE_THREAD.into()),
            model: "gpt-5.5".into(),
        }
    );
}
