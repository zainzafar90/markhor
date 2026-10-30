#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::ids::CommandId;

use support::checkpoint::{Rig, read, rig, two_turns};
use support::control::reached;
use support::flow::page;
use support::rewind::{rewind, shown, undo, user_rows};
use support::server::TestServer;

#[tokio::test]
async fn a_crash_after_file_restore_settlement_keeps_the_chat_rewound() {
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
    let id = CommandId::new_v7();

    rig.barriers.arm(Point::AfterRestore);

    let mut pending = Box::pin(rewind(
        &rig.client,
        rig.chat,
        id,
        &target,
        expected,
        Some(vec!["README.md", "new.txt"]),
    ));

    tokio::select! {
        reply = &mut pending => panic!("rewind missed the settlement crash barrier: {}", reply.body),
        () = reached(&rig.barriers, Point::AfterRestore) => {}
    }
    drop(pending);

    let Rig {
        server, repo, chat, ..
    } = rig;

    server.crash();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let rows = user_rows(&server.client(), chat).await;

    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter().all(|row| row.1),
        "settled files and chat must survive together"
    );
    assert_eq!(read(&repo, "README.md"), "hello\n");
    assert!(!repo.join("new.txt").exists());
    assert_eq!(
        rewind(&server.client(), chat, id, &target, expected, None)
            .await
            .value()["replayed"],
        true
    );
    server.stop();
}

#[tokio::test]
async fn a_crash_after_file_undo_settlement_keeps_the_chat_unhidden() {
    crash_undo_at(Point::AfterRestore).await;
}

#[tokio::test]
async fn a_crash_mid_file_undo_finishes_the_chat_repair_before_serving() {
    crash_undo_at(Point::MidRestore).await;
}

async fn crash_undo_at(point: Point) {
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
    let id = CommandId::new_v7();
    let reply = rewind(
        &rig.client,
        rig.chat,
        id,
        &target,
        expected,
        Some(vec!["README.md", "new.txt"]),
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    rig.barriers.arm(point);

    let text_id = id.to_string();
    let mut pending = Box::pin(undo(&rig.client, rig.chat, &text_id));

    tokio::select! {
        reply = &mut pending => panic!("undo missed the settlement crash barrier: {}", reply.body),
        () = reached(&rig.barriers, point) => {}
    }
    drop(pending);

    let Rig {
        server, repo, chat, ..
    } = rig;

    server.crash();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let rows = user_rows(&server.client(), chat).await;

    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter().all(|row| !row.1),
        "settled undo cannot leave a cut active"
    );
    assert_eq!(read(&repo, "README.md"), "turn two\n");
    assert_eq!(read(&repo, "new.txt"), "made by the agent\n");
    assert_eq!(
        undo(&server.client(), chat, &text_id).await.value()["replayed"],
        true
    );
    server.stop();
}
