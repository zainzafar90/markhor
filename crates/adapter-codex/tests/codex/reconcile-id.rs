use std::time::Duration;

use markhor_contract::adapter::Adapter;
use markhor_contract::context_window::COMPACT_COMMAND;
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use serde_json::{Value, json};

use crate::fake_codex::{FAKE_THREAD, FakeCodex, fake_history, fast_timeouts};
use crate::reconcile::{history, request};

const AT: i64 = 1_792_843_200;

fn turn(id: &str, started: i64, items: Value) -> Value {
    json!({ "id": id, "status": "completed", "startedAt": started, "items": items, "error": null })
}

fn user(text: &str, client_id: Option<&str>) -> Value {
    json!({
        "type": "userMessage", "id": "u", "clientId": client_id,
        "content": [{ "type": "text", "text": text, "text_elements": [] }],
    })
}

async fn answer(fake: &FakeCodex, request: ReconcileRequest) -> Reconciled {
    let receiver = fake.adapter(fast_timeouts()).reconcile(request).unwrap();

    tokio::time::timeout(Duration::from_secs(15), receiver)
        .await
        .unwrap()
        .unwrap()
}

#[tokio::test]
async fn the_client_message_id_finds_a_turn_whose_text_differs() {
    let probe = fake_history(&history(Vec::new()));
    let asked = request(&probe, FAKE_THREAD, true);
    let run_id = asked.run_id.to_string();
    let said = [
        user("Reference (read-only): /x\n\nSay hello", Some(&run_id)),
        json!({ "type": "agentMessage", "id": "a", "text": "Hi" }),
    ];
    let fake = fake_history(&history(vec![turn("ours", AT + 1, json!(said))]));
    let asked = ReconcileRequest {
        started: false,
        steers: Vec::new(),
        cwd: fake.cwd.display().to_string(),
        ..asked
    };

    assert_eq!(
        answer(&fake, asked).await,
        Reconciled::Completed {
            evidence: "codex turn ours completed".into(),
            text: Some("Hi".into()),
        }
    );
}

#[tokio::test]
async fn a_compaction_since_dispatch_completes_a_compact_run() {
    let compaction = json!([{ "type": "contextCompaction", "id": "c" }]);
    let fake = fake_history(&history(vec![turn("ours", AT + 2, compaction)]));
    let asked = ReconcileRequest {
        started: false,
        steers: Vec::new(),
        prompt: COMPACT_COMMAND.to_owned(),
        ..request(&fake, FAKE_THREAD, true)
    };

    assert_eq!(
        answer(&fake, asked).await,
        Reconciled::Completed {
            evidence: "codex turn ours completed".into(),
            text: None,
        }
    );
}

#[tokio::test]
async fn another_runs_client_id_cannot_complete_an_identical_prompt() {
    for started in [AT - 3, AT + 1] {
        let other = turn(
            "other",
            started,
            json!([user("Say hello", Some("another-run"))]),
        );
        let fake = fake_history(&history(vec![other]));

        assert!(matches!(
            answer(&fake, request(&fake, FAKE_THREAD, true)).await,
            Reconciled::NotStarted { .. }
        ));
    }
}

#[tokio::test]
async fn a_compaction_before_dispatch_cannot_prove_the_new_command_ran() {
    let compaction = json!([{ "type": "contextCompaction", "id": "old" }]);
    let fake = fake_history(&history(vec![turn("old", AT - 3, compaction)]));
    let asked = ReconcileRequest {
        started: false,
        steers: Vec::new(),
        prompt: COMPACT_COMMAND.to_owned(),
        ..request(&fake, FAKE_THREAD, true)
    };

    assert!(matches!(
        answer(&fake, asked).await,
        Reconciled::Unknown { .. }
    ));
}

#[tokio::test]
async fn second_precision_history_cannot_prove_a_compaction_after_fractional_dispatch() {
    let compaction = json!([{ "type": "contextCompaction", "id": "old" }]);
    let fake = fake_history(&history(vec![turn("old", AT, compaction)]));
    let asked = ReconcileRequest {
        started: false,
        steers: Vec::new(),
        prompt: COMPACT_COMMAND.to_owned(),
        dispatched_at: "2026-10-24T12:00:00.900Z".into(),
        ..request(&fake, FAKE_THREAD, true)
    };

    assert!(matches!(
        answer(&fake, asked).await,
        Reconciled::Unknown { .. }
    ));
}

#[tokio::test]
async fn a_bare_not_found_read_error_is_not_proof_the_turn_never_ran() {
    let reply = json!({ "id": "{{id}}",
        "error": { "code": -32603, "message": "failed to open state db: entity not found" } });
    let fake = fake_history(&reply);
    let asked = request(&fake, FAKE_THREAD, false);

    assert!(matches!(
        answer(&fake, asked).await,
        Reconciled::Unknown { .. }
    ));
}

#[tokio::test]
async fn thread_not_found_on_a_first_turn_was_not_started() {
    let reply = json!({ "id": "{{id}}",
        "error": { "code": -32600, "message": format!("thread not found: {FAKE_THREAD}") } });
    let fake = fake_history(&reply);
    let asked = request(&fake, FAKE_THREAD, false);

    assert!(matches!(
        answer(&fake, asked).await,
        Reconciled::NotStarted { .. }
    ));
}
