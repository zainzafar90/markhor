use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;
use zenro_adapter_claude::{ClaudeAdapter, Timeouts, steer_uuid};
use zenro_contract::adapter::Adapter;
use zenro_contract::ids::{CommandId, NativeSessionId, RunId};
use zenro_contract::reconcile::{ReconcileRequest, Reconciled};

const PROMPT_AT: &str = "2026-10-24T10:00:01.000Z";

fn user(text: &str, uuid: &str) -> String {
    json!({"type": "user", "uuid": uuid, "message": {"role": "user", "content": text},
        "isSidechain": false, "timestamp": PROMPT_AT})
    .to_string()
}

fn assistant(text: &str, stop: &str) -> String {
    json!({"type": "assistant", "uuid": "a", "message": {"role": "assistant",
        "content": [{"type": "text", "text": text}], "stop_reason": stop},
        "isSidechain": false, "timestamp": PROMPT_AT})
    .to_string()
}

async fn judged(run_id: RunId, lines: &[String]) -> Reconciled {
    let root = TempDir::new().unwrap();
    let session = uuid::Uuid::now_v7().to_string();
    let project = root.path().join("projects/-tmp-work");

    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(
        project.join(format!("{session}.jsonl")),
        lines.join("\n") + "\n",
    )
    .unwrap();

    let adapter = ClaudeAdapter::new(Some("/nonexistent/claude".into()), Timeouts::default())
        .with_config_root(root.path().to_path_buf());
    let receiver = adapter
        .reconcile(ReconcileRequest {
            run_id,
            native_session_id: NativeSessionId(session),
            cwd: "/tmp/work".to_owned(),
            prompt: "Say hello".to_owned(),
            dispatched_at: "2026-10-24T10:00:00.000Z".to_owned(),
            resume: true,
            shown_text: String::new(),
            config_dir: None,
        })
        .unwrap();

    tokio::time::timeout(Duration::from_secs(5), receiver)
        .await
        .unwrap()
        .unwrap()
}

fn history(run_id: RunId, steer: &str, tail: &[String]) -> Vec<String> {
    let mut lines = vec![
        user("Say hello", &run_id.to_string()),
        assistant("Starting.", "end_turn"),
        user("also do this", steer),
    ];

    lines.extend_from_slice(tail);

    lines
}

#[tokio::test]
async fn the_answer_after_a_steer_is_part_of_the_recovered_turn() {
    let run_id = RunId::new_v7();
    let steer = steer_uuid(run_id, CommandId::new_v7()).to_string();
    let lines = history(run_id, &steer, &[assistant("Steered answer.", "end_turn")]);

    assert_eq!(
        judged(run_id, &lines).await,
        Reconciled::Completed {
            evidence: "prompt found, Claude finished the turn".to_owned(),
            text: Some("Starting.\n\nSteered answer.".to_owned()),
        }
    );
}

#[tokio::test]
async fn a_steer_claude_never_answered_leaves_the_turn_unfinished() {
    let run_id = RunId::new_v7();
    let steer = steer_uuid(run_id, CommandId::new_v7()).to_string();

    assert!(matches!(
        judged(run_id, &history(run_id, &steer, &[])).await,
        Reconciled::Interrupted { .. }
    ));
}

#[tokio::test]
async fn an_input_zenro_cannot_place_makes_the_verdict_unknown() {
    let run_id = RunId::new_v7();
    let foreign = uuid::Uuid::now_v7().to_string();
    let lines = history(
        run_id,
        &foreign,
        &[assistant("Typed elsewhere.", "end_turn")],
    );

    assert!(matches!(
        judged(run_id, &lines).await,
        Reconciled::Unknown { .. }
    ));
}

#[tokio::test]
async fn another_runs_steer_is_not_this_runs() {
    let run_id = RunId::new_v7();
    let other = steer_uuid(RunId::new_v7(), CommandId::new_v7()).to_string();
    let lines = history(run_id, &other, &[assistant("Elsewhere.", "end_turn")]);

    assert!(matches!(
        judged(run_id, &lines).await,
        Reconciled::Unknown { .. }
    ));
}

#[tokio::test]
async fn a_stop_marker_between_inputs_is_not_a_foreign_input() {
    let run_id = RunId::new_v7();
    let steer = steer_uuid(run_id, CommandId::new_v7()).to_string();
    let marker = user("[Request interrupted by user for tool use]", "m");
    let lines = [
        user("Say hello", &run_id.to_string()),
        marker,
        user("also do this", &steer),
        assistant("Redirected.", "end_turn"),
    ];

    assert!(matches!(
        judged(run_id, &lines).await,
        Reconciled::Completed { .. }
    ));
}
