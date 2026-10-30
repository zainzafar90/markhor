#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::flow::{page, send_new, wait_status};
use support::transfer_moves::{chat_of, local, peer, preview, start_move, wait_move};
use support::transfer_world::{dirty, move_world, pushed_chat};
use support::workspace::git;

fn target_chat(view: &serde_json::Value) -> ConversationId {
    serde_json::from_value(view["target_conversation_id"].clone()).unwrap()
}

#[tokio::test]
async fn the_dry_run_lists_what_moves_the_target_folder_and_the_agent_before_anything_is_locked() {
    let world = move_world().await;
    let (chat, folder) = pushed_chat(&world, 2).await;

    dirty(&folder);

    let shown = preview(&world.hub.hub.client(), chat, local(), peer("mac")).await;

    assert_eq!(shown["refusals"], json!([]), "{shown}");
    assert_eq!(shown["moves"]["turns"], 2);
    assert_eq!(shown["folder"]["state"], "matched");
    assert_eq!(shown["folder"]["uncommitted_files"], 2);
    assert_eq!(shown["target_name"], "mac");
    assert_eq!(shown["target_agent"]["enabled"], true);

    let sends = send_new(&world.hub.hub.client(), chat, "still unlocked").await;

    wait_status(
        &world.hub.hub.client(),
        chat,
        sends,
        CommandStatus::Completed,
    )
    .await;
}

#[tokio::test]
async fn a_chat_moves_to_a_new_worktree_on_its_branch_with_its_uncommitted_changes() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let mac = world.hub.mac.client();
    let (chat, folder) = pushed_chat(&world, 2).await;
    let branch = git(&folder, &["branch", "--show-current"]);

    dirty(&folder);

    let before = git(&folder, &["status", "--porcelain"]);
    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;

    assert_eq!(done["state"], "committed", "{done}");

    let moved = target_chat(&done);
    let arrived = chat_of(&mac, moved).await.unwrap();
    let worktree = std::path::PathBuf::from(arrived_cwd(&world, moved));

    assert!(arrived["worktree_id"].is_string());

    assert_eq!(git(&worktree, &["branch", "--show-current"]), branch);
    assert_eq!(
        std::fs::read_to_string(worktree.join("README.md")).unwrap(),
        "hello\nedited on the vps\n"
    );
    assert_eq!(
        std::fs::read_to_string(worktree.join("fresh.txt")).unwrap(),
        "untracked\n"
    );
    assert_eq!(git(&world.mac_repo, &["status", "--porcelain"]), "");
    assert_eq!(git(&folder, &["status", "--porcelain"]), before);
    assert!(page(&mac, moved).await.blocks.len() >= 4);
}

fn arrived_cwd(world: &support::transfer_world::MoveWorld, moved: ConversationId) -> String {
    world
        .mac_repo
        .join(".markhor-worktrees")
        .join(moved.to_string())
        .to_string_lossy()
        .into_owned()
}

#[tokio::test]
async fn the_source_is_archived_read_only_with_a_link_forward_and_is_never_deleted() {
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let (chat, _) = pushed_chat(&world, 1).await;
    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;

    assert_eq!(done["state"], "committed", "{done}");

    let source = chat_of(&hub, chat).await.unwrap();

    assert_eq!(source["archived"], true);
    assert_eq!(source["chat_move"]["stage"], "moved");
    assert_eq!(source["chat_move"]["direction"], "to");
    assert_eq!(source["chat_move"]["machine"], "mac");
    assert_eq!(
        source["chat_move"]["other_conversation_id"],
        done["target_conversation_id"]
    );

    let refused = hub
        .post(
            &format!("/v1/conversations/{chat}/commands"),
            &support::flow::queue_next(markhor_contract::ids::CommandId::new_v7(), "late"),
        )
        .await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(refused.value()["error"], "chat_moving");
    assert!(!page(&hub, chat).await.blocks.is_empty());
}

#[tokio::test]
async fn the_first_turn_on_the_target_starts_a_fresh_session_seeded_with_a_brief_naming_the_source()
{
    let world = move_world().await;
    let hub = world.hub.hub.client();
    let mac = world.hub.mac.client();
    let (chat, _) = pushed_chat(&world, 2).await;
    let (transfer, _) = start_move(&hub, chat, local(), peer("mac")).await;
    let done = wait_move(&hub, transfer, &["committed", "failed", "unknown"]).await;
    let moved = target_chat(&done);
    let command = send_new(&mac, moved, "carry on").await;

    wait_status(&mac, moved, command, CommandStatus::Completed).await;

    let started = world.mac_adapter.starts().pop().unwrap();

    assert!(!started.resume, "the native session stayed on the source");
    assert!(
        started.text.contains("This conversation moved from"),
        "{}",
        started.text
    );
    assert!(started.text.contains("User:\nprompt 0"));
    assert!(started.text.ends_with("\n\ncarry on"));

    let divider = page(&mac, moved)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            markhor_contract::block::BlockKind::AgentSwitch { facts } => Some(facts),
            _ => None,
        })
        .unwrap();

    assert_eq!(
        divider.switch_kind,
        markhor_contract::handoff::SwitchKind::Moved
    );
    assert!(divider.moved_from.is_some());
    assert!(divider.brief_tokens.is_some());
}
