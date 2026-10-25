use std::path::PathBuf;

use serde_json::{Value, json};
use zenro_contract::adapter::{Adapter, AdapterError};
use zenro_contract::ids::{NativeSessionId, RunId};
use zenro_contract::reconcile::{ReconcileRequest, Reconciled};

use crate::fake_pi::{FakePi, fake, fast_timeouts};

const DISPATCHED_AT: &str = "2026-10-25T10:00:00.000Z";
const DISPATCHED_MS: i64 = 1_792_922_400_000;
const SESSION: &str = "0190f0a0-0000-7000-8000-0000000000aa";

fn request(fake: &FakePi, prompt: &str, resume: bool) -> ReconcileRequest {
    ReconcileRequest {
        run_id: RunId::new_v7(),
        native_session_id: NativeSessionId(SESSION.into()),
        cwd: fake.cwd.display().to_string(),
        prompt: prompt.into(),
        dispatched_at: DISPATCHED_AT.into(),
        resume,
    }
}

fn session_file(fake: &FakePi) -> PathBuf {
    let cwd = fake.cwd.display().to_string();
    let folder = format!("--{}--", cwd.trim_start_matches('/').replace('/', "-"));
    let dir = fake.agent.join("sessions").join(folder);

    std::fs::create_dir_all(&dir).unwrap();
    dir.join(format!("2026-10-25T10-00-01-000Z_{SESSION}.jsonl"))
}

fn write_history(fake: &FakePi, said: &str, stop: &str) {
    let message = |message: Value| json!({ "type": "message", "message": message }).to_string();
    let lines = [
        json!({ "type": "session", "version": 3, "id": SESSION }).to_string(),
        message(json!({ "role": "user", "content": said, "timestamp": DISPATCHED_MS + 10 })),
        message(json!({
            "role": "assistant", "stopReason": stop, "timestamp": DISPATCHED_MS + 20,
            "content": [{ "type": "text", "text": "Recovered answer" }],
        })),
    ];

    std::fs::write(session_file(fake), lines.join("\n") + "\n").unwrap();
}

async fn verdict(fake: &FakePi, request: ReconcileRequest) -> Reconciled {
    fake.adapter(fast_timeouts())
        .reconcile(request)
        .unwrap()
        .await
        .unwrap()
}

#[tokio::test]
async fn a_finished_turn_in_pi_history_is_completed_with_its_text() {
    let fake = fake("turn", "text-turn.jsonl");

    write_history(&fake, "Say hello", "stop");

    assert_eq!(
        verdict(&fake, request(&fake, "Say hello", false)).await,
        Reconciled::Completed {
            evidence: "prompt found, pi finished the turn".into(),
            text: Some("Recovered answer".into()),
        }
    );
}

#[tokio::test]
async fn a_first_turn_with_reference_lines_is_found_by_its_receipt_text() {
    let fake = fake("turn", "text-turn.jsonl");

    write_history(
        &fake,
        "Reference (read-only): /refs/cards — card patterns\nReference (read-only): /refs/x\n\nSay hello",
        "stop",
    );

    assert!(matches!(
        verdict(&fake, request(&fake, "Say hello", false)).await,
        Reconciled::Completed { .. }
    ));
}

#[tokio::test]
async fn unfinished_missing_and_unreadable_histories_never_complete() {
    let fake = fake("turn", "text-turn.jsonl");

    assert!(matches!(
        verdict(&fake, request(&fake, "Say hello", false)).await,
        Reconciled::NotStarted { .. }
    ));
    assert!(matches!(
        verdict(&fake, request(&fake, "Say hello", true)).await,
        Reconciled::Unknown { .. }
    ));

    write_history(&fake, "Say hello", "aborted");

    assert!(matches!(
        verdict(&fake, request(&fake, "Say hello", false)).await,
        Reconciled::Interrupted { .. }
    ));
    assert!(
        matches!(
            verdict(&fake, request(&fake, "Something else", false)).await,
            Reconciled::Unknown { .. }
        ),
        "a newer prompt pi saved could be this one, rewritten"
    );
    assert!(matches!(
        verdict(&fake, request(&fake, "/skill:review", false)).await,
        Reconciled::Unknown { .. }
    ));
}

#[tokio::test]
async fn reconcile_rejects_ids_pi_would_not_accept() {
    let fake = fake("turn", "text-turn.jsonl");
    let mut bad = request(&fake, "Say hello", false);

    bad.native_session_id.0 = "../escape".into();

    assert!(matches!(
        fake.adapter(fast_timeouts()).reconcile(bad),
        Err(AdapterError::InvalidRequest(_))
    ));
}
