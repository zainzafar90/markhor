#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::block::BlockKind;
use markhor_contract::ids::CommandId;

use support::checkpoint::{Rig, read, rig, two_turns, write};
use support::flow::page;
use support::rewind::{preview, rewind, shown, undo, user_rows};

/* user message block ids, oldest first */
async fn user_blocks(rig: &Rig) -> Vec<String> {
    let mut blocks: Vec<(u64, String)> = page(&rig.client, rig.chat)
        .await
        .blocks
        .iter()
        .filter(|block| matches!(block.kind, BlockKind::UserText { .. }))
        .map(|block| (block.ordinal, block.block_id.0.clone()))
        .collect();

    blocks.sort();
    blocks.into_iter().map(|(_, id)| id).collect()
}

#[tokio::test]
async fn the_preview_lists_the_files_the_rewound_turns_touched() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;

    let blocks = user_blocks(&rig).await;
    let seen = preview(&rig.client, rig.chat, &blocks[0]).await;
    let value = seen.value();

    assert_eq!(value["chat"]["state"], "available");
    assert_eq!(value["turns"], 2);
    assert_eq!(value["files"]["state"], "available");
    assert_eq!(value["files"]["files"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn rewinding_with_files_puts_them_back_and_folds_the_chat() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;
    write(&rig.repo, "mine.txt", "the user's own file\n");

    let blocks = user_blocks(&rig).await;
    let expected = shown(&rig.client, rig.chat).await;
    let reply = rewind(
        &rig.client,
        rig.chat,
        CommandId::new_v7(),
        &blocks[0],
        expected,
        Some(vec!["README.md", "new.txt"]),
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["state"]["files_restored"], 2);
    assert_eq!(read(&rig.repo, "README.md"), "hello\n");
    assert!(!rig.repo.join("new.txt").exists());
    assert_eq!(read(&rig.repo, "mine.txt"), "the user's own file\n");
    assert!(
        user_rows(&rig.client, rig.chat)
            .await
            .iter()
            .all(|row| row.1)
    );
}

#[tokio::test]
async fn undo_brings_back_the_turns_and_the_files_from_the_safety_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;

    let blocks = user_blocks(&rig).await;
    let expected = shown(&rig.client, rig.chat).await;
    let id = CommandId::new_v7();

    rewind(
        &rig.client,
        rig.chat,
        id,
        &blocks[0],
        expected,
        Some(vec!["README.md", "new.txt"]),
    )
    .await;

    let undone = undo(&rig.client, rig.chat, &id.to_string()).await;

    assert_eq!(undone.status, 200, "{}", undone.body);
    assert_eq!(read(&rig.repo, "README.md"), "turn two\n");
    assert_eq!(read(&rig.repo, "new.txt"), "made by the agent\n");
    assert!(
        user_rows(&rig.client, rig.chat)
            .await
            .iter()
            .all(|row| !row.1)
    );
}

#[tokio::test]
async fn a_path_outside_the_restore_stops_the_rewind_before_anything_changes() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;

    let blocks = user_blocks(&rig).await;
    let expected = shown(&rig.client, rig.chat).await;
    let reply = rewind(
        &rig.client,
        rig.chat,
        CommandId::new_v7(),
        &blocks[0],
        expected,
        Some(vec!["not-part-of-it.txt"]),
    )
    .await;

    assert_eq!(reply.status, 400);
    assert_eq!(read(&rig.repo, "README.md"), "turn two\n");
    assert!(
        user_rows(&rig.client, rig.chat)
            .await
            .iter()
            .all(|row| !row.1)
    );
}
