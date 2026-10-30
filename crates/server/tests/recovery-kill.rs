#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::RunEndStatus;
use markhor_contract::ids::{CommandId, ConversationId};

use support::binary::{Binary, spawn_markhor};
use support::flow::{create_conversation, page, send_new, wait_status};
use support::recovery::{
    RECOVERED_PAUSE, alive, hanging_prompt, paused_reason, recorded_group, starts_in_journal,
    wait_gone, wait_reconciled,
};

struct Crashed {
    server: Binary,
    conversation: ConversationId,
    command: CommandId,
}

/* kill -9 mid-turn, prove the gap, restart */
async fn crash_mid_turn(dir: &Path, outcome: &str) -> Crashed {
    let mut first = spawn_markhor(dir).await;
    let client = first.client.clone();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, &hanging_prompt(outcome, true)).await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;

    let group = recorded_group(dir).expect("agent group recorded");

    first.child.kill().await.unwrap();
    assert!(alive(group), "kill -9 leaves the agent group running");

    let server = spawn_markhor(dir).await;

    wait_gone(group).await;
    assert_eq!(recorded_group(dir), None, "record cleared with the run");

    Crashed {
        server,
        conversation,
        command,
    }
}

fn run_end(blocks: &[Block]) -> Option<(RunEndStatus, Option<String>)> {
    blocks.iter().find_map(|block| match &block.kind {
        BlockKind::RunStatus { status, error, .. } => Some((*status, error.clone())),
        _ => None,
    })
}

async fn assert_settled(crashed: &Crashed, status: CommandStatus, outcome: &str) {
    let client = &crashed.server.client;

    wait_status(client, crashed.conversation, crashed.command, status).await;
    assert_eq!(wait_reconciled(client).await["outcome"], outcome);
    assert_eq!(starts_in_journal(client).await, 1, "nothing re-sent");
    assert_eq!(
        paused_reason(client, crashed.conversation).await.as_deref(),
        Some(RECOVERED_PAUSE)
    );
}

#[tokio::test]
async fn kill_9_then_not_started_fails_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let crashed = crash_mid_turn(dir.path(), "not_started").await;

    assert_settled(&crashed, CommandStatus::Failed, "not_started").await;

    let blocks = page(&crashed.server.client, crashed.conversation)
        .await
        .blocks;

    assert_eq!(
        run_end(&blocks),
        Some((
            RunEndStatus::Failed,
            Some("never reached the agent (checked its history)".to_owned())
        ))
    );
}

#[tokio::test]
async fn kill_9_then_completed_recovers_the_answer() {
    let dir = tempfile::tempdir().unwrap();
    let crashed = crash_mid_turn(dir.path(), "completed:Recovered answer").await;

    assert_settled(&crashed, CommandStatus::Completed, "completed").await;

    let blocks = page(&crashed.server.client, crashed.conversation)
        .await
        .blocks;
    let recovered = blocks
        .iter()
        .find(|block| block.block_id.0.ends_with(":recovered"))
        .expect("recovered assistant block");

    assert_eq!(
        recovered.kind,
        BlockKind::AssistantText {
            text: "Recovered answer".to_owned()
        }
    );
    assert_eq!(run_end(&blocks), Some((RunEndStatus::Completed, None)));
}

#[tokio::test]
async fn kill_9_then_interrupted_marks_it_interrupted() {
    let dir = tempfile::tempdir().unwrap();
    let crashed = crash_mid_turn(dir.path(), "interrupted").await;

    assert_settled(&crashed, CommandStatus::Interrupted, "interrupted").await;

    let blocks = page(&crashed.server.client, crashed.conversation)
        .await
        .blocks;

    assert_eq!(run_end(&blocks), Some((RunEndStatus::Interrupted, None)));
}

#[tokio::test]
async fn kill_9_then_unknown_leaves_it_to_the_user() {
    let dir = tempfile::tempdir().unwrap();
    let crashed = crash_mid_turn(dir.path(), "unknown").await;

    assert_settled(&crashed, CommandStatus::DispatchUnknown, "unknown").await;

    let blocks = page(&crashed.server.client, crashed.conversation)
        .await
        .blocks;

    assert_eq!(run_end(&blocks), None);
}
