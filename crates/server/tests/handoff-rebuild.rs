#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use markhor_contract::ids::CommandId;

use support::binary::{markhor_cli, text};
use support::bookmark::block_id;
use support::flow::create_conversation;
use support::handoff::{pick, pick_fresh, say, start};
use support::recovery::database;
use support::rewind::{rewind, shown};
use support::snapshot::snapshot;

/* proves the rebuild derives the agent, sessions and dividers, not keeps them */
const TAMPER: &str = "
DELETE FROM block_search;
DELETE FROM blocks;
DELETE FROM chat_sessions;
DELETE FROM usage_checkpoints;
UPDATE command_states SET status = 'queued', run_id = NULL, resolution = NULL, edited_text = NULL;
UPDATE conversations SET revision = 0, next_queue_position = 1, next_ordinal = 1,
    queue_paused_reason = 'tampered', resume_session_id = NULL, last_activity_at = 'x',
    harness = 'opencode', acp_agent = NULL, default_model = 'tampered', permission_mode = 'auto',
    plan = 'on', effort = 'x', pending_switch = 'x';
";

async fn rebuild(dir: &std::path::Path) -> (bool, String) {
    let args: [&OsStr; 3] = ["rebuild".as_ref(), "--data-dir".as_ref(), dir.as_ref()];
    let output = markhor_cli(&args).await;

    (output.status.success(), text(&output.stderr))
}

#[tokio::test]
async fn rebuild_recreates_agents_session_entries_dividers_and_a_rewind_across_a_switch() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();

    agents.claude.track_native_turns();
    agents.codex.track_native_turns();

    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;
    say(&client, chat, "two").await;
    pick(&client, chat, "claude").await;
    say(&client, chat, "three").await;
    pick_fresh(&client, chat, "claude").await;
    say(&client, chat, "four").await;

    let third = {
        let blocks = support::flow::page(&client, chat).await.blocks;
        blocks
            .iter()
            .find_map(|block| match &block.kind {
                markhor_contract::block::BlockKind::UserText { text, .. } if text == "three" => {
                    block.command_id
                }
                _ => None,
            })
            .unwrap()
    };
    let expected = shown(&client, chat).await;
    let undone = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(third),
        expected,
        None,
    )
    .await;

    assert_eq!(undone.status, 200, "{}", undone.body);
    pick(&client, chat, "opencode").await;
    server.stop();

    let (server, _) = start(dir.path());
    let before = snapshot(&server.client(), dir.path(), &[]).await;

    server.stop();
    database(dir.path()).execute_batch(TAMPER).unwrap();

    let (rebuilt, why) = rebuild(dir.path()).await;

    assert!(rebuilt, "{why}");

    let (server, _) = start(dir.path());
    let after = snapshot(&server.client(), dir.path(), &[]).await;

    assert_eq!(after, before);
    server.stop();
}
