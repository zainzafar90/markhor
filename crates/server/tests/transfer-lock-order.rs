#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::Point;
use markhor_contract::block::BlockKind;
use markhor_contract::ids::{CommandId, TransferId};

use support::checkpoint::{rig, two_turns};
use support::control::reached;
use support::flow::page;
use support::hub::hub_client;
use support::rewind::{rewind, shown, undo};
use support::workspace::git;

#[tokio::test]
async fn a_move_that_locks_during_an_undo_reads_the_chat_only_after_the_undo_finished() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;

    let bare = dir.path().join("remote.git");

    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    git(
        &rig.repo,
        &["remote", "add", "origin", bare.to_str().unwrap()],
    );

    let branch = git(&rig.repo, &["branch", "--show-current"]);

    git(&rig.repo, &["push", "-q", "-u", "origin", &branch]);

    let first = page(&rig.client, rig.chat)
        .await
        .blocks
        .into_iter()
        .filter(|block| matches!(block.kind, BlockKind::UserText { .. }))
        .min_by_key(|block| block.ordinal)
        .unwrap();
    let expected = shown(&rig.client, rig.chat).await;
    let id = CommandId::new_v7();
    let files = Some(vec!["README.md", "new.txt"]);

    rewind(
        &rig.client,
        rig.chat,
        id,
        &first.block_id.0,
        expected,
        files,
    )
    .await;
    rig.barriers.arm(Point::AfterUndoCheck);

    let text = id.to_string();
    let undoing = undo(&rig.client, rig.chat, &text);
    let transfer = TransferId::new_v7();
    let lock_path = format!("/v1/transfers/{transfer}/source/{}/lock", rig.chat);
    let body = serde_json::json!({ "target_name": "mac" });
    let hub = hub_client(&rig.server, "hub");
    let moving = async {
        reached(&rig.barriers, Point::AfterUndoCheck).await;

        let mut locking = Box::pin(hub.post(&lock_path, &body));

        tokio::select! {
            _ = &mut locking => panic!("the move read the chat while the undo still held it"),
            () = tokio::time::sleep(Duration::from_millis(400)) => {}
        }

        rig.barriers.release(Point::AfterUndoCheck);

        locking.await
    };
    let (undone, locked) = tokio::join!(undoing, moving);

    assert_eq!(undone.status, 200, "{}", undone.body);
    assert_eq!(locked.status, 200, "{}", locked.body);
    assert_eq!(
        locked.value()["facts"]["moves"]["turns"],
        2,
        "the manifest must show the turns the undo brought back"
    );
}
