use crate::fake_claude::{collect, ended, fake, fast_timeouts};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::RunNotice;

#[tokio::test]
async fn a_lost_session_cannot_send_a_fresh_prompt_without_a_durable_owner() {
    let fake = fake("replay", "text-turn.jsonl");

    fake.env("FAKE_CLAUDE_LOST", "stderr");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(true, None));
    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            ..
        }
    ));
    assert!(!fake.log.join("stdin").exists());
}

#[tokio::test]
async fn the_prompt_line_carries_the_run_id_as_its_uuid() {
    let fake = fake("replay", "text-turn.jsonl");
    let request = fake.request(false, None);
    let run_id = request.run_id.to_string();
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    let sent: serde_json::Value = serde_json::from_str(fake.logged("stdin").trim()).unwrap();

    assert_eq!(sent["uuid"], run_id);
}

async fn lost_session_turn(how: &str) {
    let fake = fake("replay", "text-turn.jsonl");

    fake.env("FAKE_CLAUDE_LOST", how);

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(true, None));
    let events = collect(&mut handle).await;
    let lost = events
        .iter()
        .position(|event| *event == AdapterEvent::ResumeLost);

    assert_eq!(lost, Some(events.len() - 2), "{how}: {events:?}");
    assert_eq!(fake.logged("spawns").lines().count(), 1, "no retry here");
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::SessionStarted { .. })),
        "{how}: {events:?}"
    );
    assert!(!events.contains(&AdapterEvent::Notice(RunNotice::context_lost())));
    assert_eq!(
        ended(&events),
        &AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("the agent's session is gone".to_owned()),
        }
    );
}

#[tokio::test]
async fn a_lost_session_on_stderr_is_reported_not_restarted() {
    lost_session_turn("stderr").await;
}

#[tokio::test]
async fn a_lost_session_as_a_result_error_is_reported_not_restarted() {
    lost_session_turn("result").await;
}
