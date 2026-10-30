use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::ids::NativeSessionId;
use serde_json::json;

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

#[tokio::test]
async fn an_externally_busy_session_is_rejected_before_any_session_write() {
    let fake = busy_fake(1);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), resumed(&fake));
    let events = collect(&mut handle).await;

    let writes: Vec<_> = fake
        .requests()
        .into_iter()
        .filter(|request| request["method"] != "GET")
        .collect();

    assert!(writes.is_empty(), "busy session was changed: {writes:?}");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            ..
        }
    ));
}

#[tokio::test]
async fn buffered_old_start_and_end_cannot_admit_a_new_prompt() {
    let fake = fake_with(
        "busy-resume-turn",
        json!({
            "busy": { "session": SESSION, "polls": 1 },
            "busy_events": [
                { "type": "session.execution.started", "data": { "sessionID": SESSION } },
                { "type": "session.text.delta", "data": {
                    "sessionID": SESSION, "assistantMessageID": "msg_old",
                    "ordinal": 0, "delta": "OLD"
                } },
                { "type": "session.execution.succeeded", "data": { "sessionID": SESSION } }
            ]
        }),
    );
    let (_adapter, mut handle) = fake.start(fast_timeouts(), resumed(&fake));
    let events = collect(&mut handle).await;

    assert!(
        fake.calls("POST", &format!("/api/session/{SESSION}/prompt"))
            .is_empty(),
        "a prompt was queued behind the buffered execution"
    );
    assert_eq!(text_of(&events), "");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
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
        } => assert!(error.contains("busy"), "{error}"),
        other => panic!("expected a failed end: {other:?}"),
    }

    assert!(
        fake.calls("POST", &format!("/api/session/{SESSION}/prompt"))
            .is_empty()
    );
}

#[tokio::test]
async fn an_unavailable_busy_check_cannot_authorize_session_writes() {
    let fake = fake_with("text-turn", json!({ "busy_status": 404 }));
    let (_adapter, mut handle) = fake.start(fast_timeouts(), resumed(&fake));
    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            ..
        }
    ));
    assert!(
        fake.requests()
            .iter()
            .all(|request| request["method"] == "GET")
    );
}

#[tokio::test]
async fn an_idle_resumed_session_is_prompted_without_an_interrupt() {
    let fake = busy_fake(0);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), resumed(&fake));

    collect(&mut handle).await;

    let order: Vec<String> = fake
        .requests()
        .iter()
        .map(|request| format!("{} {}", request["method"], request["path"]))
        .collect();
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
