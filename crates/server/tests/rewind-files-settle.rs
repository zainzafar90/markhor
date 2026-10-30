#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Point;
use markhor_contract::ids::CommandId;

use support::checkpoint::{read, rig, two_turns};
use support::control::reached;
use support::flow::{page, send_new};
use support::rewind::{rewind, shown};

#[tokio::test]
async fn a_chat_changed_mid_restore_returns_rewind_stale_after_the_files_go_back() {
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
        reply = &mut pending => panic!("rewind missed the restore barrier: {}", reply.body),
        () = reached(&rig.barriers, Point::MidRestore) => {}
    }

    send_new(&rig.client, rig.chat, "sent during the restore").await;
    rig.barriers.release(Point::MidRestore);

    let reply = pending.await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(
        reply.value()["error"],
        "rewind_stale",
        "the client needs the settlement code"
    );
    assert_eq!(read(&rig.repo, "README.md"), "turn two\n");
    assert_eq!(read(&rig.repo, "new.txt"), "made by the agent\n");
    rig.server.stop();
}
