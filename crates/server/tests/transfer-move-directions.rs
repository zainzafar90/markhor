#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::ConversationId;
use serde_json::Value;

use markhor_contract::command::CommandStatus;
use support::flow::{create_conversation, page, send_new, wait_status};
use support::transfer_moves::{chat_of, local, peer, preview, start_move, wait_move};
use support::transfer_world::{add_peer_server, dirty, move_world, pushed_chat};
use support::workspace::git;

fn target_chat(view: &Value) -> ConversationId {
    serde_json::from_value(view["target_conversation_id"].clone()).unwrap()
}

#[tokio::test]
async fn a_moved_chat_moves_back_as_a_new_chat_in_a_new_worktree_not_an_undo() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let mac = world.hub.mac.client();
    let (chat, original) = pushed_chat(&world, 1).await;
    let (there, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let on_mac = target_chat(&wait_move(&hub, there, &["committed", "failed", "unknown"]).await);

    /* the branch is still checked out by the archived source on the hub */
    let worktree = world
        .mac_repo
        .join(".markhor-worktrees")
        .join(on_mac.to_string());

    std::fs::write(worktree.join("from-mac.txt"), "written on the mac\n").unwrap();

    let (back, _) = start_move(&hub, on_mac, peer("mac"), local()).await;
    let done = wait_move(&hub, back, &["committed", "failed", "unknown"]).await;

    assert_eq!(done["state"], "committed", "{done}");

    let returned = target_chat(&done);

    assert_ne!(returned, chat, "a move back is a new chat");
    assert_ne!(returned, on_mac);

    let folder = world
        .hub_repo
        .join(".markhor-worktrees")
        .join(returned.to_string());

    assert_eq!(
        std::fs::read_to_string(folder.join("from-mac.txt")).unwrap(),
        "written on the mac\n"
    );
    assert_ne!(folder, original);
    assert!(chat_of(&hub, chat).await.unwrap()["archived"] == true);
    assert!(chat_of(&mac, on_mac).await.unwrap()["archived"] == true);
    assert!(!git(&folder, &["branch", "--show-current"]).is_empty());
}

#[tokio::test]
async fn a_chat_with_no_folder_moves_its_conversation_and_the_dry_run_says_files_stay() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let chat = create_conversation(&hub).await;
    let command = send_new(&hub, chat, "no folder here").await;

    wait_status(&hub, chat, command, CommandStatus::Completed).await;

    let shown = preview(&hub, chat, local(), peer("mac")).await;

    assert_eq!(shown["folder"]["state"], "none");
    assert_eq!(shown["refusals"], serde_json::json!([]));

    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;

    assert_eq!(done["state"], "committed", "{done}");
    assert!(
        !page(&world.hub.mac.client(), target_chat(&done))
            .await
            .blocks
            .is_empty()
    );
}

#[tokio::test]
async fn the_hub_relays_a_chat_between_two_peers_without_being_either() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let box_server = add_peer_server(&world, "box");
    let mac = world.hub.mac.client();
    let chat = create_conversation(&mac).await;
    let command = send_new(&mac, chat, "start on the mac").await;

    wait_status(&mac, chat, command, CommandStatus::Completed).await;

    let (transfer, _) = start_move(&hub, chat, peer("mac"), peer("box")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;

    assert_eq!(done["state"], "committed", "{done}");

    let landed = chat_of(&box_server.client(), target_chat(&done))
        .await
        .unwrap();

    assert_eq!(landed["chat_move"]["direction"], "from");
    assert!(
        chat_of(&hub, chat).await.is_none(),
        "the hub never held the chat"
    );
    assert_eq!(chat_of(&mac, chat).await.unwrap()["archived"], true);
}

#[tokio::test]
async fn uncommitted_changes_on_a_chat_that_was_never_pushed_are_a_dry_run_refusal_not_a_failed_move()
 {
    let world = move_world().await;
    let (chat, folder) = pushed_chat(&world, 1).await;

    dirty(&folder);
    std::fs::write(folder.join("later.txt"), "more\n").unwrap();
    git(&folder, &["add", "later.txt"]);
    git(&folder, &["commit", "-q", "-m", "unpushed"]);

    let shown = preview(&world.hub.hub.client(), chat, local(), peer("mac")).await;
    let reasons: Vec<&str> = shown["refusals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|each| each["reason"].as_str().unwrap())
        .collect();

    assert_eq!(reasons, ["branch_not_pushed"], "{shown}");
}
