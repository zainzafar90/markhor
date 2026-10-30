#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::{ConversationId, ProjectId};
use serde_json::{Value, json};

use support::client::Client;
use support::server::TestServer;
use support::workspace::{git, home, make_repo, open_project, worktree_chat};

async fn merged(client: &Client, repo: &Path, project: ProjectId) -> (ConversationId, Value) {
    let (chat, created) = worktree_chat(client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap());

    std::fs::write(folder.join(format!("feature-{chat}")), "done\n").unwrap();
    git(folder, &["add", "-A"]);
    git(folder, &["commit", "-qm", "feature"]);

    let branch = git(folder, &["branch", "--show-current"]);

    git(repo, &["merge", "-q", "--ff-only", &branch]);

    (chat, created)
}

async fn archive(client: &Client, chat: ConversationId) {
    let reply = client
        .post(&format!("/v1/conversations/{chat}/archive"), &json!({}))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
}

#[tokio::test]
async fn cleanup_removes_only_confirmed_preview_ids() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (first_chat, first) = merged(&client, &repo, project).await;

    archive(&client, first_chat).await;

    let (second_chat, second) = merged(&client, &repo, project).await;
    let preview = client
        .post("/v1/worktrees/cleanup", &json!({ "dry_run": true }))
        .await;

    assert_eq!(preview.status, 200, "{}", preview.body);

    let preview = preview.value();
    let ids: Vec<_> = preview["removed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["worktree_id"].clone())
        .collect();

    assert_eq!(ids, vec![first["worktree_id"].clone()]);

    archive(&client, second_chat).await;

    let done = client
        .post(
            "/v1/worktrees/cleanup",
            &json!({ "dry_run": false, "ids": ids }),
        )
        .await;

    assert_eq!(done.status, 200, "{}", done.body);
    assert_eq!(done.value()["removed"].as_array().unwrap().len(), 1);
    assert!(!Path::new(first["cwd"].as_str().unwrap()).exists());
    assert!(Path::new(second["cwd"].as_str().unwrap()).exists());
}
