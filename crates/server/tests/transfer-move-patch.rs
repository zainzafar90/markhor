#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use zenro_contract::ids::ConversationId;

use support::script_flow::{runs, script, set_scripts};
use support::transfer_moves::{chats, local, peer, start_move, wait_move};
use support::transfer_world::{dirty, move_world, pushed_chat};

fn target_chat(view: &Value) -> ConversationId {
    serde_json::from_value(view["target_conversation_id"].clone()).unwrap()
}

#[tokio::test]
async fn a_moved_chat_never_launches_the_targets_setup_script_over_the_senders_files() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let mac = world.hub.mac.client();
    let (chat, folder) = pushed_chat(&world, 1).await;
    let setup = script("setup", "echo ran > setup-ran.txt", 30);

    assert_eq!(
        set_scripts(&mac, world.mac_project, json!([setup]))
            .await
            .status,
        200
    );
    dirty(&folder);

    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;

    assert_eq!(done["state"], "committed", "{done}");
    assert!(
        runs(&mac, target_chat(&done)).await.is_empty(),
        "setup must wait for the person on the target"
    );
}

#[tokio::test]
async fn a_patch_that_creates_a_symlink_is_refused_and_leaves_nothing_on_the_target() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let mac = world.hub.mac.client();
    let (chat, folder) = pushed_chat(&world, 1).await;

    dirty(&folder);
    std::os::unix::fs::symlink("/etc", folder.join("outside")).unwrap();

    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;
    let leftovers = world
        .mac_repo
        .join(".zenro-worktrees")
        .read_dir()
        .map(|dir| dir.count())
        .unwrap_or(0);

    assert_eq!(done["state"], "failed", "{done}");
    assert!(chats(&mac, false).await.is_empty());
    assert_eq!(leftovers, 0, "the new worktree was dropped");
}
