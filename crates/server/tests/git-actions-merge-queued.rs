#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use serde_json::{Value, json};

use support::client::HttpReply;
use support::git_actions::{git_post, git_status, merge_body, serve_with_gh};
use support::workspace::{worktree_chat, worktrees};

async fn merge_with(markers: &[&str]) -> (HttpReply, Value) {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let client = &world.binary.client;
    let (chat, created) = worktree_chat(client, world.project).await;

    std::fs::write(
        Path::new(created["cwd"].as_str().unwrap()).join("a.txt"),
        "a\n",
    )
    .unwrap();

    for action in ["commit", "push", "pr"] {
        let reply = git_post(client, chat, action, &json!({})).await;

        assert_eq!(reply.status, 200, "{action}: {}", reply.body);
    }

    let status = git_status(client, chat).await;
    let open = json!({
        "number": 7, "url": "https://github.com/zain/site/pull/7", "state": "OPEN",
        "isDraft": false, "headRefName": status.branch.unwrap(),
        "headRefOid": "a".repeat(40), "statusCheckRollup": [],
    });

    world.gh.set_pr(&open.to_string());

    for marker in markers {
        std::fs::write(world.gh.state.join(marker), "").unwrap();
    }

    let pin = merge_body(client, chat, json!({})).await;
    let merged = git_post(client, chat, "merge", &pin).await;

    (merged, worktrees(client, world.project).await)
}

async fn merged_world(queue: bool) -> (Value, Value) {
    let markers: &[&str] = if queue { &["queue-merge"] } else { &[] };
    let (merged, list) = merge_with(markers).await;

    assert_eq!(merged.status, 200, "{}", merged.body);

    (merged.value(), list)
}

#[tokio::test]
async fn a_merge_the_host_only_queued_reads_queued_and_leaves_the_worktree_active() {
    let (reply, list) = merged_world(true).await;

    assert_eq!(reply["queued"], json!(true), "{reply}");
    assert_eq!(reply["done"], json!(true));
    assert_ne!(list["worktrees"][0]["state"], json!("merged"));
}

#[tokio::test]
async fn a_merge_the_host_completed_is_not_queued_and_marks_the_worktree_merged() {
    let (reply, list) = merged_world(false).await;

    assert!(reply.get("queued").is_none(), "{reply}");
    assert_eq!(list["worktrees"][0]["state"], json!("merged"));
}

#[tokio::test]
async fn a_merge_whose_result_cannot_be_read_is_unknown_not_queued() {
    let (reply, list) = merge_with(&["unreadable-after-merge"]).await;

    assert_eq!(reply.status, 504, "{}", reply.body);
    assert_eq!(reply.value()["error"], json!("gh_timeout"));
    assert_ne!(list["worktrees"][0]["state"], json!("merged"));
}
