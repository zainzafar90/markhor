#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Point;
use markhor_contract::ids::{CommandId, ConversationId};

use support::checkpoint::{rig, two_turns};
use support::control::reached;
use support::flow::page;
use support::rewind::{fork, rewind, shown};

#[tokio::test]
async fn a_fork_cannot_read_a_source_while_its_rewind_is_restoring_files() {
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
        Some(vec!["README.md"]),
    ));

    tokio::select! {
        reply = &mut pending => panic!("rewind missed the file barrier: {}", reply.body),
        () = reached(&rig.barriers, Point::MidRestore) => {}
    }

    let reply = fork(&rig.client, rig.chat, ConversationId::new_v7(), &target).await;

    rig.barriers.release(Point::MidRestore);
    assert_eq!(pending.await.status, 200);
    assert_eq!(reply.status, 409, "{}", reply.body);
}
