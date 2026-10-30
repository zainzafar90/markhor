#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;
use std::path::Path;

use markhor_adapter_fake::Script;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use support::binary::{markhor_cli, text};
use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::snapshot::snapshot;
use support::transfer_moves::{local, peer, start_move, wait_move};
use support::transfer_world::move_world;

/* proves the rebuild derives the moved blocks, links and pending seed, not keeps them */
const TAMPER: &str = "
DELETE FROM block_search;
DELETE FROM blocks;
DELETE FROM command_states;
DELETE FROM chat_moves;
DELETE FROM message_bookmarks;
UPDATE conversations SET revision = 0, next_queue_position = 1, next_ordinal = 1,
    queue_paused_reason = 'tampered', resume_session_id = NULL, pending_switch = 'x',
    archived_at = NULL;
";

async fn rebuild(dir: &Path) -> (bool, String) {
    let args: [&OsStr; 3] = ["rebuild".as_ref(), "--data-dir".as_ref(), dir.as_ref()];
    let output = markhor_cli(&args).await;

    (output.status.success(), text(&output.stderr))
}

#[tokio::test]
async fn rebuilding_both_machines_after_a_move_derives_the_blocks_links_and_seed_from_the_journal()
{
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let chat = create_conversation(&hub).await;

    world.hub_adapter.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("boom")),
    );

    let failed = send_new(&hub, chat, "fails").await;

    wait_status(&hub, chat, failed, CommandStatus::Failed).await;
    send_new(&hub, chat, "queued across").await;

    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed"]).await;

    assert_eq!(done["state"], "committed", "{done}");

    let hub_dir = world.hub.hub.data_dir.clone();
    let mac_dir = world.hub.mac.data_dir.clone();

    world.hub.hub.stop();
    world.hub.mac.stop();

    for (dir, name) in [(&hub_dir, "hub"), (&mac_dir, "mac")] {
        let server = support::server::TestServer::start(dir, FakeAdapter::new(Barriers::new()));
        let before = snapshot(&server.client(), dir, &[]).await;

        server.stop();
        database(dir).execute_batch(TAMPER).unwrap();

        let (rebuilt, why) = rebuild(dir).await;

        assert!(rebuilt, "{name}: {why}");

        let server = support::server::TestServer::start(dir, FakeAdapter::new(Barriers::new()));
        let after = snapshot(&server.client(), dir, &[]).await;

        assert_eq!(after, before, "{name} differs after a rebuild");
        server.stop();
    }
}
