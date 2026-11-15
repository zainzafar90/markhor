#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::git_actions::{git_post, serve_with_gh};
use support::workspace::worktree_chat;

async fn open_pr_of(client: &support::client::Client, chat: ConversationId) -> Value {
    let reply = client.get("/v1/conversations").await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let list = reply.value();
    let listed = list["conversations"].as_array().unwrap();
    let found = listed
        .iter()
        .find(|item| item["conversation_id"] == json!(chat))
        .unwrap();

    found.get("open_pr").cloned().unwrap_or(Value::Null)
}

#[tokio::test]
async fn a_chat_whose_worktree_has_a_pull_request_lists_open_pr() {
    let dirs = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(dirs.0.path(), dirs.1.path()).await;
    let client = &world.binary.client;
    let (chat, created) = worktree_chat(client, world.project).await;

    std::fs::write(
        Path::new(created["cwd"].as_str().unwrap()).join("a.txt"),
        "a\n",
    )
    .unwrap();

    for action in ["commit", "push"] {
        let reply = git_post(client, chat, action, &json!({})).await;

        assert_eq!(reply.status, 200, "{action}: {}", reply.body);
    }

    assert_eq!(open_pr_of(client, chat).await, Value::Null);

    let opened = git_post(client, chat, "pr", &json!({})).await;

    assert_eq!(opened.status, 200, "{}", opened.body);
    assert_eq!(open_pr_of(client, chat).await, json!(true));
}
