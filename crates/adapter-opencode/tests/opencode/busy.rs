use serde_json::json;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use zenro_contract::ids::NativeSessionId;

use crate::fake_opencode::{FakeOpenCode, collect, ended, fake_with, fast_timeouts, text_of};

const SESSION: &str = "ses_existing7";

fn busy_fake(polls: u32) -> FakeOpenCode {
    fake_with(
        "busy-resume-turn",
        json!({ "busy": { "session": SESSION, "polls": polls } }),
    )
}

fn resumed(fake: &FakeOpenCode) -> TurnRequest {
    TurnRequest {
        resume: true,
        native_session_id: NativeSessionId(SESSION.into()),
        ..fake.request()
    }
}

fn paths(fake: &FakeOpenCode) -> Vec<String> {
    fake.requests()
        .iter()
        .map(|request| format!("{} {}", request["method"], request["path"]))
        .collect()
}

#[tokio::test]
async fn a_busy_session_is_stopped_before_the_prompt_and_its_old_output_is_not_shown() {
    let fake = busy_fake(1);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), resumed(&fake));
    let events = collect(&mut handle).await;
    let order = paths(&fake);
    let at = |call: &str| order.iter().position(|seen| seen == call);
    let interrupt = at(&format!("\"POST\" \"/api/session/{SESSION}/interrupt\""));
    let prompt = at(&format!("\"POST\" \"/api/session/{SESSION}/prompt\""));

    assert!(interrupt.is_some() && interrupt < prompt, "{order:?}");
    assert_eq!(text_of(&events), "NEW");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}

#[tokio::test]
async fn a_session_that_stays_busy_fails_clearly_and_is_never_prompted() {
    let fake = busy_fake(1000);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), resumed(&fake));
    let events = collect(&mut handle).await;

    match ended(&events) {
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some(error),
        } => assert!(error.contains("still stopping"), "{error}"),
        other => panic!("expected a failed end: {other:?}"),
    }

    assert!(
        fake.calls("POST", &format!("/api/session/{SESSION}/prompt"))
            .is_empty()
    );
}

#[tokio::test]
async fn an_idle_resumed_session_is_prompted_without_an_interrupt() {
    let fake = busy_fake(0);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), resumed(&fake));

    collect(&mut handle).await;

    let order = paths(&fake);
    let prompt = order
        .iter()
        .position(|seen| seen == &format!("\"POST\" \"/api/session/{SESSION}/prompt\""))
        .unwrap();
    let checks = order[..prompt]
        .iter()
        .filter(|seen| *seen == "\"GET\" \"/api/session/active\"")
        .count();

    assert_eq!(checks, 1, "one busy check before the prompt");
    assert!(
        fake.calls("POST", &format!("/api/session/{SESSION}/interrupt"))
            .is_empty()
    );
}
