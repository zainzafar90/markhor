#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Script, Step};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::handoff::SwitchKind;

use support::binary::markhor_cli;
use support::flow::{create_conversation, page, send_new, wait_status};
use support::handoff::{brief_of, dividers, pick, say, scripted_reply, start};
use support::recovery::database;
use support::snapshot::snapshot;

fn lost_resume() -> Script {
    Script::new()
        .step(Step::Emit(AdapterEvent::ResumeLost))
        .end(TurnEndStatus::Failed, Some("the agent's session is gone"))
}

fn kinds(blocks: &[markhor_contract::block::Block]) -> Vec<SwitchKind> {
    blocks
        .iter()
        .filter_map(|block| match &block.kind {
            BlockKind::AgentSwitch { facts } => Some(facts.switch_kind),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn a_lost_resume_starts_a_fresh_session_with_the_history_brief_before_the_prompt() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.push_script(scripted_reply("reply one"));
    say(&client, chat, "one").await;
    agents.claude.push_script(lost_resume());
    say(&client, chat, "two").await;

    let starts = agents.claude.starts();

    assert_eq!(starts.len(), 3, "the lost attempt, then one restart");
    assert!(starts[1].resume, "the lost attempt tried the old session");
    assert!(!starts[2].resume);
    assert_ne!(starts[2].native_session_id, starts[0].native_session_id);
    assert!(
        starts[2]
            .text
            .starts_with("Earlier conversation in this chat")
    );
    assert!(starts[2].text.contains("User:\none"));
    assert!(starts[2].text.contains("Assistant:\nreply one"));
    assert!(starts[2].text.ends_with("\n\ntwo"));

    let found = dividers(&client, chat).await;

    assert_eq!(kinds(&found), vec![SwitchKind::StartedFresh]);
    assert!(
        brief_of(&client, &found[0])
            .await
            .unwrap()
            .contains("User:\none")
    );
    server.stop();
}

#[tokio::test]
async fn a_lost_resume_after_a_switch_back_replaces_the_delta_brief_with_the_whole_history() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;
    say(&client, chat, "two").await;
    pick(&client, chat, "claude").await;
    agents.claude.push_script(lost_resume());
    say(&client, chat, "three").await;

    let sent = agents.claude.starts().pop().unwrap();

    assert!(!sent.resume);
    assert!(sent.text.starts_with("Earlier conversation in this chat"));
    assert!(!sent.text.starts_with("Since you last ran"));
    assert!(sent.text.contains("User:\none"));
    assert!(sent.text.contains("User:\ntwo"));

    let found = dividers(&client, chat).await;

    assert_eq!(
        kinds(&found),
        vec![
            SwitchKind::Switched,
            SwitchKind::Switched,
            SwitchKind::StartedFresh
        ]
    );
    server.stop();
}

#[tokio::test]
async fn a_lost_resume_is_refused_when_another_chat_holds_the_native_thread() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let other = create_conversation(&client).await;

    say(&client, chat, "one").await;
    server.stop();

    let shared = agents.claude.starts()[0].native_session_id.0.clone();

    database(dir.path())
        .execute(
            "UPDATE conversations SET native_session_id = ?2 WHERE conversation_id = ?1",
            rusqlite::params![other.to_string(), shared],
        )
        .unwrap();

    let (server, agents) = start(dir.path());
    let client = server.client();

    agents.claude.push_script(lost_resume());

    let command = send_new(&client, chat, "two").await;

    wait_status(&client, chat, command, CommandStatus::Failed).await;

    let error = run_error(&page(&client, chat).await.blocks);

    assert!(error.contains("used by another chat"), "{error}");
    assert_eq!(
        agents.claude.starts().len(),
        1,
        "no fresh session was started"
    );
    server.stop();
}

fn run_error(blocks: &[markhor_contract::block::Block]) -> String {
    blocks
        .iter()
        .find_map(|block| match &block.kind {
            BlockKind::RunStatus { error, .. } => error.clone(),
            _ => None,
        })
        .unwrap_or_default()
}

/* proves rebuild derives the restart; keeps none of it */
const TAMPER: &str = "
DELETE FROM block_search;
DELETE FROM blocks;
DELETE FROM chat_sessions;
DELETE FROM usage_checkpoints;
UPDATE command_states SET status = 'queued', run_id = NULL, resolution = NULL, edited_text = NULL;
UPDATE conversations SET revision = 0, next_queue_position = 1, next_ordinal = 1,
    queue_paused_reason = 'tampered', resume_session_id = NULL, last_activity_at = 'x',
    pending_switch = 'x', native_session_id = 'x';
";

#[tokio::test]
async fn a_rebuild_recreates_the_restart_a_lost_resume_made() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;
    agents.claude.push_script(lost_resume());
    say(&client, chat, "two").await;
    server.stop();

    let (server, _) = start(dir.path());
    let before = snapshot(&server.client(), dir.path(), &[]).await;

    server.stop();
    database(dir.path()).execute_batch(TAMPER).unwrap();

    let args: [&std::ffi::OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];
    let output = markhor_cli(&args).await;

    assert!(output.status.success());

    let (server, _) = start(dir.path());

    assert_eq!(snapshot(&server.client(), dir.path(), &[]).await, before);
    server.stop();
}
