#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use support::bookmark::{block_id, chat_with_turns};
use support::checkpoint::{rig, two_turns};
use support::control::reached;
use support::flow::{command_status, page, send_new, wait_status};
use support::rewind::{rewind, shown};
use support::server::TestServer;
use support::workspace::worktree_chat;

#[tokio::test]
async fn a_claim_that_passed_the_first_hold_check_must_wait_for_the_rewind_cut() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;

    barriers.arm(Point::BeforeClaimAdmission);
    barriers.arm(Point::AfterClaimAdmission);

    let queued = send_new(&client, chat, "after rewind").await;

    reached(&barriers, Point::BeforeClaimAdmission).await;

    let expected = shown(&client, chat).await;
    let target = block_id(commands[1]);

    barriers.arm(Point::AfterSessionRead);

    let mut pending = Box::pin(rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &target,
        expected,
        None,
    ));

    tokio::select! {
        reply = &mut pending => panic!("rewind missed its cut barrier: {}", reply.body),
        () = reached(&barriers, Point::AfterSessionRead) => {}
    }

    barriers.release(Point::BeforeClaimAdmission);
    reached(&barriers, Point::AfterClaimAdmission).await;

    let status = command_status(&client, chat, queued).await;

    barriers.release(Point::AfterClaimAdmission);
    barriers.release(Point::AfterSessionRead);

    let reply = pending.await;

    assert_eq!(
        status,
        CommandStatus::Queued,
        "admission must recheck the hold under its gate"
    );
    assert_eq!(reply.status, 200, "{}", reply.body);
    wait_status(&client, chat, queued, CommandStatus::Completed).await;
    assert!(adapter.starts().last().unwrap().cut.is_some());
    server.stop();
}

#[tokio::test]
async fn a_folder_another_chat_is_restoring_does_not_block_rewind() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;

    let (other, _) = worktree_chat(&rig.client, rig.project).await;
    let mut turns = Vec::new();

    for text in ["first", "second"] {
        let command = send_new(&rig.client, other, text).await;

        wait_status(&rig.client, other, command, CommandStatus::Completed).await;
        turns.push(command);
    }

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

    let mut restoring = Box::pin(rewind(
        &rig.client,
        rig.chat,
        CommandId::new_v7(),
        &target,
        expected,
        Some(vec!["README.md", "new.txt"]),
    ));

    tokio::select! {
        reply = &mut restoring => panic!("rewind missed the restore barrier: {}", reply.body),
        () = reached(&rig.barriers, Point::MidRestore) => {}
    }

    let shown_other = shown(&rig.client, other).await;
    let reply = rewind(
        &rig.client,
        other,
        CommandId::new_v7(),
        &block_id(turns[1]),
        shown_other,
        None,
    )
    .await;

    rig.barriers.release(Point::MidRestore);

    assert_eq!(reply.status, 200, "only file restores need the folder");
    assert_eq!(restoring.await.status, 200);
    rig.server.stop();
}
