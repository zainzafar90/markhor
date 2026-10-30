#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use support::accounts::{added, chat_on, pick_account, say, start};
use support::binary::{markhor_cli, text};
use support::recovery::database;
use support::snapshot::snapshot;
use support::usage_flow::{limits, limits_turn, window};

/* proves the rebuild derives the account of a chat, its sessions and its limits */
const TAMPER: &str = "
DELETE FROM block_search;
DELETE FROM blocks;
DELETE FROM chat_sessions;
DELETE FROM account_limits;
DELETE FROM usage_checkpoints;
UPDATE command_states SET status = 'queued', run_id = NULL, resolution = NULL, edited_text = NULL;
UPDATE conversations SET revision = 0, next_queue_position = 1, next_ordinal = 1,
    queue_paused_reason = 'tampered', resume_session_id = NULL, last_activity_at = 'x',
    default_model = 'tampered', permission_mode = 'auto', plan = 'on', effort = 'x',
    pending_switch = 'x', account_id = NULL;
";

async fn rebuild(dir: &std::path::Path) -> (bool, String) {
    let args: [&OsStr; 3] = ["rebuild".as_ref(), "--data-dir".as_ref(), dir.as_ref()];
    let output = markhor_cli(&args).await;

    (output.status.success(), text(&output.stderr))
}

#[tokio::test]
async fn rebuild_recreates_a_chats_account_its_account_sessions_and_the_accounts_limits() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let work = added(&client, "claude", "Work").await;
    let id = work["account_id"].as_str().unwrap();
    let chat = chat_on(&client, "claude", id).await;

    world.claude.track_native_turns();
    world
        .claude
        .push_script(limits_turn(limits(vec![window("five_hour", 0.7)], None)));
    say(&client, chat, "one").await;
    pick_account(&client, chat, "claude", None).await;
    say(&client, chat, "two").await;
    pick_account(&client, chat, "claude", Some(id)).await;
    world.server.stop();

    let world = start(dir.path());
    let before = snapshot(&world.server.client(), dir.path(), &[]).await;

    world.server.stop();
    database(dir.path()).execute_batch(TAMPER).unwrap();

    let (rebuilt, why) = rebuild(dir.path()).await;

    assert!(rebuilt, "{why}");

    let world = start(dir.path());
    let after = snapshot(&world.server.client(), dir.path(), &[]).await;

    assert_eq!(after, before);
    assert_eq!(
        after["list"]["conversations"][0]["account_id"].as_str(),
        Some(id)
    );
    world.server.stop();
}
