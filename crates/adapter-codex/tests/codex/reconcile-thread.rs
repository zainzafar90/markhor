use std::time::Duration;

use markhor_adapter_codex::Timeouts;
use markhor_contract::adapter::Adapter;
use markhor_contract::reconcile::Reconciled;
use serde_json::json;

use crate::fake_codex::{FAKE_THREAD, fake, fake_history, fast_timeouts, group_gone};
use crate::reconcile::{history, reconcile, reconcile_with, request};

#[tokio::test]
async fn an_unknown_thread_is_not_started_only_on_a_first_turn() {
    let missing = json!({
        "id": "{{id}}",
        "error": { "code": -32600, "message": format!("thread not found: {FAKE_THREAD}") },
    });

    let first = reconcile(&fake_history(&missing), false).await;
    let resumed = reconcile(&fake_history(&missing), true).await;

    assert_eq!(
        first,
        Reconciled::NotStarted {
            evidence: format!("codex has no such thread: thread not found: {FAKE_THREAD}"),
        }
    );
    assert!(matches!(resumed, Reconciled::Unknown { reason } if reason.contains("could not read")));
}

#[tokio::test]
async fn a_missing_thread_message_without_the_request_code_proves_nothing() {
    let internal = json!({
        "id": "{{id}}",
        "error": { "code": -32603, "message": format!("thread not found: {FAKE_THREAD}") },
    });

    let answer = reconcile(&fake_history(&internal), false).await;

    assert!(matches!(answer, Reconciled::Unknown { reason } if reason.contains("could not read")));
}

#[tokio::test]
async fn a_never_assigned_thread_is_not_started_without_spawning() {
    let fake = fake_history(&history(vec![]));
    let adapter = fake.adapter(fast_timeouts());

    let answer = adapter
        .reconcile(request(&fake, "markhor-picked", false))
        .unwrap();

    assert!(matches!(
        answer.await.unwrap(),
        Reconciled::NotStarted { .. }
    ));
    assert!(!fake.log.join("args").exists(), "fake must not be spawned");
}

#[tokio::test]
async fn a_silent_app_server_times_out_as_unknown_and_is_killed() {
    let fake = fake("hang", "text-turn.jsonl");
    let timeouts = Timeouts {
        reconcile: Duration::from_millis(1500),
        ..fast_timeouts()
    };

    let answer = reconcile_with(&fake, timeouts, true).await;

    assert_eq!(
        answer,
        Reconciled::Unknown {
            reason: "codex history read timed out after 1.5s".into(),
        }
    );
    assert!(group_gone(fake.logged_pid("pid")).await);
}
