#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::command::CommandStatus;
use serde_json::{Value, json};

use support::flow::{journal, queue_next, send_new, wait_status};
use support::transfer_dead::{branches, killed_mid_copy, restart_mac};
use support::transfer_moves::wait_move;
use support::workspace::git;

#[tokio::test]
async fn a_mac_killed_mid_copy_leaves_the_source_locked_and_untouched_until_it_returns() {
    let dead = killed_mid_copy().await;
    let client = dead.hub.client();
    let refused = client
        .post(
            &format!("/v1/conversations/{}/commands", dead.chat),
            &queue_next(markhor_contract::ids::CommandId::new_v7(), "while moving"),
        )
        .await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert!(
        refused.value()["message"]
            .as_str()
            .unwrap()
            .starts_with("Moving to")
    );
    assert_eq!(
        journal(&client).await,
        dead.before,
        "the source journal is byte-identical"
    );
    assert_eq!(git(&dead.folder, &["status", "--porcelain"]), dead.status);

    let cancelled = client
        .post(
            &format!("/v1/transfers/{}/cancel", dead.transfer),
            &json!({}),
        )
        .await;

    assert_eq!(cancelled.status, 200, "{}", cancelled.body);

    let waiting = wait_move(&client, dead.transfer, &["unknown", "failed"]).await;

    assert_eq!(
        waiting["state"], "unknown",
        "cancel cannot be confirmed while the mac is away"
    );
}

#[tokio::test]
async fn cancel_after_the_mac_returns_clears_its_hidden_chat_and_worktree_and_unlocks_the_source() {
    let dead = killed_mid_copy().await;
    let client = dead.hub.client();

    client
        .post(
            &format!("/v1/transfers/{}/cancel", dead.transfer),
            &json!({}),
        )
        .await;

    let mac = restart_mac(&dead);
    let resolved = client
        .post(
            &format!("/v1/transfers/{}/resolve", dead.transfer),
            &json!({}),
        )
        .await;

    assert_eq!(resolved.status, 200, "{}", resolved.body);

    let failed = wait_move(&client, dead.transfer, &["failed", "committed"]).await;

    assert_eq!(failed["state"], "failed", "{failed}");

    let worktree = dead
        .mac_repo
        .join(".markhor-worktrees")
        .join(dead.target.to_string());
    let listed: Value = mac.client().get("/v1/conversations").await.value();

    assert!(!worktree.exists(), "the hidden worktree is removed");
    assert!(
        !branches(&dead.mac_repo).contains("markhor/"),
        "{}",
        branches(&dead.mac_repo)
    );
    assert_eq!(listed["conversations"], json!([]));
    assert_eq!(git(&dead.folder, &["status", "--porcelain"]), dead.status);
    assert_eq!(
        journal(&client).await,
        dead.before,
        "the source journal is byte-identical"
    );

    let command = send_new(&client, dead.chat, "unlocked again").await;

    wait_status(&client, dead.chat, command, CommandStatus::Completed).await;
}

#[tokio::test]
async fn when_the_mac_returns_an_unknown_move_picks_up_from_the_target_and_commits_once() {
    let dead = killed_mid_copy().await;
    let client = dead.hub.client();
    let mac = restart_mac(&dead);

    client
        .post(
            &format!("/v1/transfers/{}/resolve", dead.transfer),
            &json!({}),
        )
        .await;

    let done = wait_move(&client, dead.transfer, &["committed", "failed"]).await;

    assert_eq!(done["state"], "committed", "{done}");

    let landed = mac.client().get("/v1/conversations").await.value();

    assert_eq!(
        landed["conversations"].as_array().unwrap().len(),
        1,
        "{landed}"
    );
    assert_eq!(
        landed["conversations"][0]["conversation_id"],
        json!(dead.target)
    );
}
