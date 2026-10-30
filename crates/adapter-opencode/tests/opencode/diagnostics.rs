use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use serde_json::json;

use crate::fake_opencode::{collect, ended, fake, fake_with, fast_timeouts};

async fn failure_of(scenario: &str, extra: serde_json::Value) -> String {
    let fake = fake_with(scenario, extra);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    match ended(&events) {
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some(error),
        } => error.clone(),
        other => panic!("not a failure: {other:?}"),
    }
}

#[tokio::test]
async fn an_opencode_older_than_2_is_refused_with_an_upgrade_message() {
    let error = failure_of("text-turn", json!({ "version": "1.14.19" })).await;

    assert!(
        error.contains("OpenCode 1.14.19 is too old for Markhor. Update to 2.0.0 or newer"),
        "{error}"
    );
}

#[tokio::test]
async fn a_server_dying_mid_turn_names_its_exit_and_stderr_past_a_bad_byte() {
    let error = failure_of("dying-turn", json!({})).await;

    assert!(error.starts_with("agent exited mid-turn"), "{error}");
    assert!(error.contains("exited with status 3"), "{error}");
    assert!(
        error.contains("panic: database disk image is malformed"),
        "{error}"
    );
}

#[tokio::test]
async fn a_server_failing_at_startup_names_its_exit_and_stderr() {
    let error = failure_of("text-turn", json!({ "start": "fail" })).await;

    assert!(error.contains("exited before listening"), "{error}");
    assert!(error.contains("exited with status 2"), "{error}");
    assert!(error.contains("opencode.json is invalid"), "{error}");
}

#[tokio::test]
async fn a_current_opencode_runs_its_turn() {
    let fake = fake("text-turn");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}
