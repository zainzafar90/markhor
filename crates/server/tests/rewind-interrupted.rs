#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;
use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::block::BlockKind;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::rewind::REWIND_INTERRUPTED_TEXT;

use support::binary::{markhor_cli, text};
use support::checkpoint::{Rig, rig, two_turns};
use support::client::Client;
use support::control::reached;
use support::flow::page;
use support::recovery::database;
use support::rewind::{rewind, shown};
use support::server::TestServer;

async fn notices(client: &Client, chat: ConversationId) -> Vec<String> {
    page(client, chat)
        .await
        .blocks
        .into_iter()
        .filter_map(|block| match block.kind {
            BlockKind::Notice { text } => Some(text),
            _ => None,
        })
        .collect()
}

async fn rebuild(data_dir: &Path) {
    let args: [&OsStr; 3] = ["rebuild".as_ref(), "--data-dir".as_ref(), data_dir.as_ref()];
    let output = markhor_cli(&args).await;

    assert!(output.status.success(), "{}", text(&output.stderr));
}

#[tokio::test]
async fn a_rewind_cut_off_mid_restore_leaves_a_notice_that_survives_rebuild() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;

    let target = page(&rig.client, rig.chat)
        .await
        .blocks
        .into_iter()
        .filter(|block| block.command_id.is_some())
        .min_by_key(|block| block.ordinal)
        .unwrap()
        .block_id
        .0;
    let expected = shown(&rig.client, rig.chat).await;

    rig.barriers.arm(Point::MidRestore);

    let mut pending = Box::pin(rewind(
        &rig.client,
        rig.chat,
        CommandId::new_v7(),
        &target,
        expected,
        Some(vec!["README.md", "new.txt"]),
    ));

    tokio::select! {
        reply = &mut pending => panic!("rewind missed the crash barrier: {}", reply.body),
        () = reached(&rig.barriers, Point::MidRestore) => {}
    }
    drop(pending);

    let Rig { server, chat, .. } = rig;

    server.crash();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let seen = notices(&server.client(), chat).await;

    assert_eq!(seen, [REWIND_INTERRUPTED_TEXT]);
    server.stop();

    database(dir.path())
        .execute_batch("DELETE FROM blocks WHERE kind = 'notice'")
        .unwrap();
    rebuild(dir.path()).await;

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    assert_eq!(
        notices(&server.client(), chat).await,
        [REWIND_INTERRUPTED_TEXT]
    );
    server.stop();
}
