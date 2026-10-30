use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};
use markhor_contract::ids::NativeSessionId;
use serde_json::Value;

use crate::fake_claude::{FakeClaude, ended, fake, fast_timeouts, fixtures};
use crate::warm::{next_turn, parked_then_completed, run, spawns, warm_request};

fn waking(frames: &str, lifecycle: bool) -> FakeClaude {
    let fake = fake("warm-wake", "text-turn.jsonl");
    let wake = fixtures().join("frames").join(frames);

    fake.env("FAKE_CLAUDE_WAKE", &wake.display().to_string());

    if lifecycle {
        fake.env("FAKE_CLAUDE_LIFECYCLE", "1");
    }

    fake
}

fn usage(events: &[AdapterEvent]) -> Option<&AdapterEvent> {
    events
        .iter()
        .find(|event| matches!(event, AdapterEvent::Usage(_)))
}

fn saw_wake(events: &[AdapterEvent]) -> bool {
    events
        .iter()
        .any(|event| *event == AdapterEvent::TextDelta("WAKE".into()))
}

fn stdin_lines(fake: &FakeClaude) -> Vec<Value> {
    fake.logged("stdin")
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/* the second turn must equal the first */
async fn wake_never_leaks(fake: FakeClaude) {
    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);
    let (_, first_events) = run(&adapter, first.clone()).await;

    tokio::time::sleep(std::time::Duration::from_millis(600)).await;

    let (_, second) = run(&adapter, next_turn(&first, "Second prompt")).await;

    assert!(!saw_wake(&second), "{second:?}");
    assert_eq!(usage(&second), usage(&first_events), "wake usage leaked");
    assert!(parked_then_completed(&second), "{second:?}");
    assert_eq!(second, first_events);
}

#[tokio::test]
async fn a_wake_turn_that_finished_while_parked_never_reaches_the_next_turn() {
    wake_never_leaks(waking("wake-done.jsonl", false)).await;
}

#[tokio::test]
async fn an_open_wake_turn_is_fenced_off_up_to_its_own_result() {
    wake_never_leaks(waking("wake-open.jsonl", false)).await;
}

#[tokio::test]
async fn with_lifecycle_reports_only_output_after_the_prompt_starts_is_the_turns() {
    wake_never_leaks(waking("wake-open.jsonl", true)).await;
}

#[tokio::test]
async fn a_turn_that_left_plan_mode_is_not_parked_so_reuse_cannot_drift() {
    let fake = fake("warm", "plan-exit.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let (_, events) = run(&adapter, warm_request(&fake)).await;

    assert!(!events.contains(&AdapterEvent::Parked), "{events:?}");
    assert!(adapter.warm_chats().is_empty());
}

#[tokio::test]
async fn a_wake_turn_running_while_parked_reports_the_agent_busy() {
    let fake = waking("wake-open.jsonl", false);
    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);

    run(&adapter, first.clone()).await;
    tokio::time::sleep(std::time::Duration::from_millis(600)).await;

    let activity = adapter.warm_activity(first.conversation_id).unwrap();

    assert!(activity.busy, "an open wake turn is background work");
    assert!(activity.last_output.is_some());
}

#[tokio::test]
async fn a_warm_turn_without_init_still_reports_session_started() {
    let fake = fake("warm", "text-turn.jsonl");

    fake.env("FAKE_CLAUDE_INIT_ONCE", "1");

    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);
    let (_, first_events) = run(&adapter, first.clone()).await;
    let (_, second) = run(&adapter, next_turn(&first, "Second prompt")).await;

    assert_eq!(second.first(), first_events.first());
    assert!(matches!(
        second.first(),
        Some(AdapterEvent::SessionStarted { model, .. }) if model == "claude-haiku-4-5-20251001"
    ));
}

#[tokio::test]
async fn a_model_or_effort_change_is_applied_to_the_live_process_before_the_prompt() {
    let fake = fake("warm", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);
    let mut next = next_turn(&first, "Second prompt");

    next.model = Some("sonnet".into());
    next.controls.effort = Some("high".into());
    run(&adapter, first).await;

    let (_, second) = run(&adapter, next).await;
    let lines = stdin_lines(&fake);
    let subtypes: Vec<&str> = lines[1..]
        .iter()
        .map(|line| line["request"]["subtype"].as_str().unwrap_or("prompt"))
        .collect();

    assert_eq!(spawns(&fake), 1, "a live change needs no respawn");
    assert_eq!(subtypes, ["set_model", "apply_flag_settings", "prompt"]);
    assert_eq!(lines[1]["request"]["model"], "sonnet");
    assert_eq!(lines[2]["request"]["settings"]["effortLevel"], "high");
    assert!(matches!(
        second.first(),
        Some(AdapterEvent::SessionStarted { model, .. }) if model == "sonnet"
    ));
    assert!(parked_then_completed(&second), "{second:?}");
}

#[tokio::test]
async fn a_refused_model_change_fails_the_turn_and_ends_the_process() {
    let fake = fake("warm", "text-turn.jsonl");

    fake.env("FAKE_CLAUDE_REFUSE", "1");

    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);
    let mut next = next_turn(&first, "Second prompt");

    next.model = Some("sonnet".into());
    run(&adapter, first).await;

    let (_, second) = run(&adapter, next).await;

    assert!(matches!(
        ended(&second),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            ..
        }
    ));
    assert!(adapter.warm_chats().is_empty());
}

#[tokio::test]
async fn a_fresh_session_or_another_session_never_continues_the_parked_process() {
    let fake = fake("warm", "text-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let first = warm_request(&fake);

    let (_, parked) = run(&adapter, first.clone()).await;

    assert!(parked_then_completed(&parked), "{parked:?}");

    let mut fresh = next_turn(&first, "New session");

    fresh.resume = false;
    fresh.native_session_id = NativeSessionId(uuid::Uuid::now_v7().to_string());
    run(&adapter, fresh).await;

    assert_eq!(spawns(&fake), 2, "the old session's process was reused");

    let mut other = next_turn(&first, "Other session");

    other.native_session_id = NativeSessionId(uuid::Uuid::now_v7().to_string());
    run(&adapter, other).await;

    assert_eq!(spawns(&fake), 3, "a resume of another session was reused");
}
