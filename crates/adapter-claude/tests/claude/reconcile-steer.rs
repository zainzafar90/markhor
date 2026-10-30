use std::time::Duration;

use markhor_adapter_claude::{ClaudeAdapter, Timeouts, steer_uuid};
use markhor_contract::adapter::Adapter;
use markhor_contract::ids::{CommandId, NativeSessionId, RunId};
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use serde_json::json;
use tempfile::TempDir;

use crate::reconcile::{reconcile_as, request};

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

async fn judged(run_id: RunId, steers: &[CommandId], lines: &[String]) -> Reconciled {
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
            started: false,
            steers: steers.to_vec(),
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

/* a run, one recorded steer and its native uuid */
fn sent() -> (RunId, [CommandId; 1], String) {
    let run_id = RunId::new_v7();
    let command = CommandId::new_v7();

    (run_id, [command], steer_uuid(run_id, command).to_string())
}

fn unknown(verdict: &Reconciled) -> bool {
    matches!(verdict, Reconciled::Unknown { .. })
}

#[tokio::test]
async fn the_answer_after_a_steer_is_part_of_the_recovered_turn() {
    let (run_id, steers, steer) = sent();
    let lines = history(run_id, &steer, &[assistant("Steered answer.", "end_turn")]);

    assert_eq!(
        judged(run_id, &steers, &lines).await,
        Reconciled::Completed {
            evidence: "prompt found, Claude finished the turn".to_owned(),
            text: Some("Starting.\n\nSteered answer.".to_owned()),
        }
    );
}

#[tokio::test]
async fn a_steer_claude_never_answered_leaves_the_turn_unfinished() {
    let (run_id, steers, steer) = sent();

    assert!(matches!(
        judged(run_id, &steers, &history(run_id, &steer, &[])).await,
        Reconciled::Interrupted { .. }
    ));
}

#[tokio::test]
async fn only_a_steer_the_run_recorded_explains_an_extra_input() {
    let (run_id, steers, _) = sent();
    let unrecorded = steer_uuid(run_id, CommandId::new_v7()).to_string();
    let other_run = steer_uuid(RunId::new_v7(), steers[0]).to_string();
    let random = uuid::Uuid::now_v7().to_string();

    for foreign in [unrecorded, other_run, random] {
        let lines = history(run_id, &foreign, &[assistant("Elsewhere.", "end_turn")]);

        assert!(unknown(&judged(run_id, &steers, &lines).await), "{foreign}");
    }
}

#[tokio::test]
async fn text_that_looks_like_bookkeeping_is_not_trusted_without_metadata() {
    let (run_id, steers, steer) = sent();
    let after_tool = [
        user("Say hello", &run_id.to_string()),
        json!({"type": "assistant", "uuid": "b", "message": {"role": "assistant",
            "content": [{"type": "tool_use", "id": "toolu_x", "name": "Bash", "input": {}}],
            "stop_reason": "tool_use"}, "isSidechain": false, "timestamp": PROMPT_AT})
        .to_string(),
        user("[Request interrupted by user for tool use]", "m"),
        assistant("Another client's answer.", "end_turn"),
    ];

    assert!(unknown(&judged(run_id, &steers, &after_tool).await));

    for text in [
        "[Request interrupted by user for tool use]",
        "<system-reminder>another client</system-reminder>",
    ] {
        let tail = [user(text, "m"), assistant("Answered it.", "end_turn")];
        let lines = history(run_id, &steer, &tail);

        assert!(unknown(&judged(run_id, &steers, &lines).await), "{text}");
    }
}

#[tokio::test]
async fn an_entry_marked_meta_is_native_bookkeeping_and_skipped() {
    let (run_id, steers, steer) = sent();
    let meta = user("<system-reminder>native</system-reminder>", "m")
        .replace("\"isSidechain\"", "\"isMeta\":true,\"isSidechain\"");
    let tail = [meta, assistant("Steered answer.", "end_turn")];

    assert!(matches!(
        judged(run_id, &steers, &history(run_id, &steer, &tail)).await,
        Reconciled::Completed { .. }
    ));
}

#[tokio::test]
async fn partial_text_written_after_a_steer_survives_an_unfinished_turn() {
    let (run_id, steers, steer) = sent();
    let partial = json!({"type": "assistant", "uuid": "b", "message": {"role": "assistant",
        "content": [{"type": "text", "text": "Half done."},
            {"type": "tool_use", "id": "toolu_x", "name": "Bash", "input": {}}],
        "stop_reason": "tool_use"}, "isSidechain": false, "timestamp": PROMPT_AT})
    .to_string();

    assert_eq!(
        judged(run_id, &steers, &history(run_id, &steer, &[partial])).await,
        Reconciled::Interrupted {
            evidence: "prompt found, Claude did not finish the turn".to_owned(),
            text: Some("Starting.\n\nHalf done.".to_owned()),
        }
    );
}

#[tokio::test]
async fn an_unanswered_tool_use_is_interrupted() {
    let verdict = reconcile_as(Some("interrupted.jsonl"), |session| request(session, true)).await;

    assert_eq!(
        verdict,
        Reconciled::Interrupted {
            evidence: "prompt found, Claude did not finish the turn".to_owned(),
            text: Some("Checking.".to_owned()),
        }
    );
}
