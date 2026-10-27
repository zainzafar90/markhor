use std::time::Duration;

use tempfile::TempDir;
use zenro_adapter_claude::{ClaudeAdapter, Timeouts};
use zenro_contract::adapter::{Adapter, AdapterError};
use zenro_contract::context_window::COMPACT_COMMAND;
use zenro_contract::ids::{NativeSessionId, RunId};
use zenro_contract::reconcile::{ReconcileRequest, Reconciled};

use crate::fake_claude::fixtures;

const DISPATCHED_AT: &str = "2026-10-24T10:00:00.000Z";

fn adapter(root: &TempDir) -> ClaudeAdapter {
    ClaudeAdapter::new(Some("/nonexistent/claude".into()), Timeouts::default())
        .with_config_root(root.path().to_path_buf())
}

pub fn request(session: &str, resume: bool) -> ReconcileRequest {
    ReconcileRequest {
        started: false,
        run_id: RunId::new_v7(),
        native_session_id: NativeSessionId(session.to_owned()),
        cwd: "/tmp/work".to_owned(),
        prompt: "Say hello".to_owned(),
        dispatched_at: DISPATCHED_AT.to_owned(),
        resume,
        shown_text: String::new(),
        config_dir: None,
    }
}

async fn reconcile(history: Option<&str>, resume: bool) -> Reconciled {
    reconcile_as(history, |session| request(session, resume)).await
}

pub async fn reconcile_as(
    history: Option<&str>,
    ask: impl FnOnce(&str) -> ReconcileRequest,
) -> Reconciled {
    let root = TempDir::new().unwrap();
    let session = uuid::Uuid::now_v7().to_string();

    std::fs::create_dir_all(root.path().join("projects/-tmp-other")).unwrap();

    if let Some(name) = history {
        let project = root.path().join("projects/-tmp-work");

        std::fs::create_dir_all(&project).unwrap();
        std::fs::copy(
            fixtures().join("history").join(name),
            project.join(format!("{session}.jsonl")),
        )
        .unwrap();
    }

    let receiver = adapter(&root).reconcile(ask(&session)).unwrap();

    tokio::time::timeout(Duration::from_secs(5), receiver)
        .await
        .expect("reconcile timed out")
        .unwrap()
}

fn not_started(evidence: &str) -> Reconciled {
    Reconciled::NotStarted {
        evidence: evidence.to_owned(),
    }
}

fn unknown(reason: &str) -> Reconciled {
    Reconciled::Unknown {
        reason: reason.to_owned(),
    }
}

#[tokio::test]
async fn a_missing_prompt_is_not_started() {
    let verdict = reconcile(Some("not-started.jsonl"), true).await;

    assert_eq!(verdict, not_started("prompt not found in Claude's history"));
}

#[tokio::test]
async fn a_missing_file_on_a_first_turn_is_not_started() {
    let verdict = reconcile(None, false).await;

    assert_eq!(
        verdict,
        not_started("no Claude history for this session yet")
    );
}

#[tokio::test]
async fn a_missing_file_on_resume_is_unknown() {
    let verdict = reconcile(None, true).await;

    assert_eq!(
        verdict,
        unknown("Claude's history file for this session is missing")
    );
}

#[tokio::test]
async fn a_finished_turn_is_completed_with_its_text() {
    let verdict = reconcile(Some("completed.jsonl"), true).await;

    assert_eq!(
        verdict,
        Reconciled::Completed {
            evidence: "prompt found, Claude finished the turn".to_owned(),
            text: Some("Let me look.\n\nHello there!".to_owned()),
        }
    );
}

#[tokio::test]
async fn an_unanswered_tool_use_is_interrupted() {
    let verdict = reconcile(Some("interrupted.jsonl"), true).await;

    assert_eq!(
        verdict,
        Reconciled::Interrupted {
            evidence: "prompt found, Claude did not finish the turn".to_owned(),
        }
    );
}

#[tokio::test]
async fn a_duplicate_prompt_is_unknown() {
    let verdict = reconcile(Some("duplicate.jsonl"), true).await;

    assert_eq!(
        verdict,
        unknown("ambiguous: the prompt appears 2 times in Claude's history")
    );
}

#[tokio::test]
async fn unparseable_history_is_unknown() {
    let verdict = reconcile(Some("garbage.jsonl"), true).await;

    assert_eq!(verdict, unknown("Claude's history could not be read"));
}

#[tokio::test]
async fn a_prompt_before_the_dispatch_window_is_ignored() {
    let verdict = reconcile(Some("before-window.jsonl"), true).await;

    assert_eq!(verdict, not_started("prompt not found in Claude's history"));
}

#[tokio::test]
async fn a_non_uuid_session_is_rejected() {
    let root = TempDir::new().unwrap();

    let result = adapter(&root).reconcile(request("../../etc/passwd", true));

    assert!(matches!(result, Err(AdapterError::InvalidRequest(_))));
}

#[tokio::test]
async fn the_turns_own_uuid_wins_over_differing_prompt_text() {
    let run_id = RunId(uuid::Uuid::parse_str("0190f0a0-0000-7000-8000-0000000000aa").unwrap());
    let verdict = reconcile_as(Some("uuid-match.jsonl"), |session| ReconcileRequest {
        started: false,
        run_id,
        prompt: "text the transcript never stored".to_owned(),
        ..request(session, true)
    })
    .await;

    assert_eq!(
        verdict,
        Reconciled::Completed {
            evidence: "prompt found, Claude finished the turn".to_owned(),
            text: Some("Hi from the uuid turn".to_owned()),
        }
    );
}

#[tokio::test]
async fn a_compact_with_a_boundary_after_dispatch_is_completed_without_user_text() {
    let compact = |session: &str| ReconcileRequest {
        started: false,
        prompt: COMPACT_COMMAND.to_owned(),
        ..request(session, true)
    };

    assert_eq!(
        reconcile_as(Some("compacted.jsonl"), compact).await,
        Reconciled::Completed {
            evidence: "Claude compacted the session after dispatch".to_owned(),
            text: None,
        }
    );
    assert_eq!(
        reconcile_as(Some("completed.jsonl"), compact).await,
        unknown("no unique compact command recorded after dispatch"),
        "a compact that left no boundary is never not_started"
    );
}
