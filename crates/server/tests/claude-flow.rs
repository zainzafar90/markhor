#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};

use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;
use markhor_contract::ids::{CommandId, ConversationId, NativeSessionId};
use markhor_contract::write::ConversationCreatedReply;
use serde_json::json;

use support::binary::spawn_markhor_with;
use support::client::Client;
use support::flow::{journal, of_type, page, send_new, wait_status};

/* the fake script; never the real claude */
fn fake_claude_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../adapter-claude/tests/fixtures")
}

fn script_turn(work: &Path, log: &Path, frames: &str) {
    let frames = fake_claude_dir().join("frames").join(frames);
    let env = format!(
        "FAKE_CLAUDE_LOG_DIR='{}'\nFAKE_CLAUDE_MODE='replay'\nFAKE_CLAUDE_FRAMES='{}'\n",
        log.display(),
        frames.display(),
    );

    std::fs::write(work.join("fake-claude.env"), env).unwrap();
}

async fn run_turn(client: &Client, conversation: ConversationId, text: &str) -> CommandId {
    let command = send_new(client, conversation, text).await;

    wait_status(client, conversation, command, CommandStatus::Completed).await;

    command
}

async fn started_session(client: &Client, command: CommandId) -> NativeSessionId {
    let events = journal(client).await;

    of_type(&events, "run.started")
        .into_iter()
        .find(|event| event.command_id == Some(command))
        .map(|event| match &event.event {
            Event::RunStarted {
                native_session_id, ..
            } => native_session_id.clone(),
            other => panic!("not run.started: {other:?}"),
        })
        .expect("run.started for the command")
}

async fn started_harness(client: &Client, command: CommandId) -> Option<&'static str> {
    let events = journal(client).await;

    match &of_type(&events, "run.started")
        .into_iter()
        .find(|event| event.command_id == Some(command))
        .expect("run.started for the command")
        .event
    {
        Event::RunStarted { harness, .. } => harness.map(|h| h.as_str()),
        other => panic!("not run.started: {other:?}"),
    }
}

#[tokio::test]
async fn claude_turns_flow_through_http_and_sse_and_resume() {
    let data = tempfile::tempdir().unwrap();
    let root = tempfile::tempdir().unwrap();
    let work = root.path().join("work");
    let log = root.path().join("log");

    std::fs::create_dir(&work).unwrap();
    std::fs::create_dir(&log).unwrap();
    script_turn(&work, &log, "text-turn.jsonl");

    let binary = fake_claude_dir().join("fake-claude.sh");
    let envs = [("MARKHOR_CLAUDE_BIN", binary.as_path())];
    let server = spawn_markhor_with(data.path(), &["--harness", "claude"], &envs).await;
    let client = server.client.clone();
    let conversation = ConversationId::new_v7();
    let body = json!({ "conversation_id": conversation, "cwd": work.to_str().unwrap() });
    let created: ConversationCreatedReply = client.post("/v1/conversations", &body).await.json();

    assert_eq!(created.harness.as_str(), "claude");

    let first = run_turn(&client, conversation, "Say hello").await;
    let session = started_session(&client, first).await;
    let args = std::fs::read_to_string(log.join("args")).unwrap();

    assert!(
        args.contains(&format!("--session-id\n{}\n", session.0)),
        "{args}"
    );
    assert!(
        std::fs::read_to_string(log.join("stdin"))
            .unwrap()
            .contains("Say hello")
    );

    let text: Vec<String> = page(&client, conversation)
        .await
        .blocks
        .into_iter()
        .filter_map(|block| match block.kind {
            BlockKind::AssistantText { text } => Some(text),
            _ => None,
        })
        .collect();

    assert_eq!(text, vec!["Hello there!"]);
    assert_eq!(started_harness(&client, first).await, Some("claude"));

    script_turn(&work, &log, "tool-turn.jsonl");

    let second = run_turn(&client, conversation, "List the files").await;
    let args = std::fs::read_to_string(log.join("args")).unwrap();

    assert!(
        args.contains(&format!("--resume\n{}\n", session.0)),
        "{args}"
    );
    assert_eq!(started_session(&client, second).await, session);

    let tool = page(&client, conversation)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::Tool {
                tool_id,
                name,
                output_preview,
                ..
            } if tool_id == "toolu_01" => Some((name, output_preview)),
            _ => None,
        });

    assert_eq!(
        tool,
        Some(("Bash".to_owned(), Some("a.txt\nb.txt".to_owned())))
    );
}
