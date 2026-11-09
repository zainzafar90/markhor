use std::path::PathBuf;

use markhor_contract::adapter::{Adapter, AdapterError};
use markhor_contract::ids::{NativeSessionId, RunId};
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use serde_json::{Value, json};

use crate::fake_pi::{FakePi, fake, fast_timeouts};

const DISPATCHED_AT: &str = "2026-10-25T10:00:00.000Z";
const DISPATCHED_MS: i64 = 1_792_922_400_000;
const SESSION: &str = "0190f0a0-0000-7000-8000-0000000000aa";

pub fn request(fake: &FakePi, prompt: &str, resume: bool) -> ReconcileRequest {
    ReconcileRequest {
        started: false,
        steers: Vec::new(),
        run_id: RunId::new_v7(),
        native_session_id: NativeSessionId(SESSION.into()),
        cwd: fake.cwd.display().to_string(),
        prompt: prompt.into(),
        dispatched_at: DISPATCHED_AT.into(),
        resume,
        shown_text: String::new(),
        config_dir: None,
        transcript_boundary: None,
    }
}

pub fn session_file(fake: &FakePi) -> PathBuf {
    let cwd = fake.cwd.display().to_string();
    let folder = format!("--{}--", cwd.trim_start_matches('/').replace('/', "-"));
    let dir = fake.agent.join("sessions").join(folder);

    std::fs::create_dir_all(&dir).unwrap();
    dir.join(format!("2026-10-25T10-00-01-000Z_{SESSION}.jsonl"))
}

pub fn write_history(fake: &FakePi, said: &str, stop: &str) {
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

#[tokio::test]
async fn the_exact_sent_text_with_reference_lines_is_found() {
    let fake = fake("turn", "text-turn.jsonl");
    let sent = "Reference (read-only): /refs/cards\n\nSay hello";

    write_history(&fake, sent, "stop");

    assert!(matches!(
        verdict(&fake, request(&fake, sent, false)).await,
        Reconciled::Completed { .. }
    ));
}

fn write_compaction(fake: &FakePi, at: &str) {
    let lines = [
        json!({ "type": "session", "version": 3, "id": SESSION }).to_string(),
        json!({ "type": "compaction", "timestamp": at, "summary": "s", "tokensBefore": 9 })
            .to_string(),
    ];

    std::fs::write(session_file(fake), lines.join("\n") + "\n").unwrap();
}

#[tokio::test]
async fn a_compact_is_completed_by_a_compaction_saved_after_dispatch() {
    let fake = fake("turn", "text-turn.jsonl");
    let compact = markhor_contract::context_window::COMPACT_COMMAND;

    write_compaction(&fake, "2026-10-25T10:00:00.500Z");

    assert_eq!(
        verdict(&fake, request(&fake, compact, true)).await,
        Reconciled::Completed {
            evidence: "pi saved a compaction after dispatch".into(),
            text: None,
        }
    );

    write_compaction(&fake, "2026-10-25T09:00:00.000Z");

    assert!(
        matches!(
            verdict(&fake, request(&fake, compact, true)).await,
            Reconciled::Unknown { .. }
        ),
        "an older compaction is not this one"
    );
}
