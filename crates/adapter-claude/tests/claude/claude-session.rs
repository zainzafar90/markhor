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
    let request = fake.request(true, None);
    let stale = request.native_session_id.0.clone();

    fake.env("FAKE_CLAUDE_LOST", how);

    let adapter = fake
        .adapter(fast_timeouts())
        .with_process_owner(std::sync::Arc::new(|_, _| {
            let (sender, receiver) = tokio::sync::oneshot::channel();

            sender.send(Ok(())).unwrap();

            receiver
        }));
    let mut handle = markhor_contract::adapter::Adapter::start_turn(&adapter, request).unwrap();
    let events = collect(&mut handle).await;
    let notice = events
        .iter()
        .position(|event| *event == AdapterEvent::Notice(RunNotice::context_lost()));
    let started = events.iter().position(|event| {
        matches!(event, AdapterEvent::SessionStarted { native_session_id, .. }
            if native_session_id.0 != stale)
    });
    let args = fake.logged("args");

    assert!(notice.is_some() && notice < started, "{how}: {events:?}");
    assert_eq!(fake.logged("spawns").lines().count(), 2, "one retry only");
    assert!(args.contains("--session-id"), "the retry starts fresh");
    assert!(!args.contains(&stale));
    assert_eq!(
        ended(&events),
        &AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}

#[tokio::test]
async fn a_lost_session_on_stderr_restarts_fresh_once_with_a_notice() {
    lost_session_turn("stderr").await;
}

#[tokio::test]
async fn a_lost_session_as_a_result_error_restarts_fresh_once_with_a_notice() {
    lost_session_turn("result").await;
}
