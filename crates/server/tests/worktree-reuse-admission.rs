#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::control::reached;
use support::flow::send_new;
use support::server::TestServer;
use support::workspace::{error_code, git, home, make_repo, open_project, worktree_chat};

#[tokio::test]
async fn reuse_refuses_dirty_merged_and_running_archived_worktrees() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap());
    let id = created["worktree_id"].as_str().unwrap();
    let reuse = || json!({ "conversation_id": ConversationId::new_v7(), "project_id": project, "mode": "worktree", "reuse_worktree": id });

    std::fs::write(folder.join("scratch.txt"), "mine\n").unwrap();
    client
        .post(&format!("/v1/conversations/{chat}/archive"), &json!({}))
        .await;

    let dirty = client.post("/v1/conversations", &reuse()).await;

    assert_eq!(error_code(&dirty), "git_busy");

    std::fs::remove_file(folder.join("scratch.txt")).unwrap();
    std::fs::write(folder.join("feature.txt"), "feature\n").unwrap();
    git(folder, &["add", "feature.txt"]);
    git(folder, &["commit", "-qm", "feature"]);
    client
        .post(&format!("/v1/conversations/{chat}/unarchive"), &json!({}))
        .await;
    barriers.arm(Point::AfterClaimAdmission);
    send_new(&client, chat, "[fake:hang]").await;
    reached(&barriers, Point::AfterClaimAdmission).await;
    client
        .post(&format!("/v1/conversations/{chat}/archive"), &json!({}))
        .await;

    let running = client.post("/v1/conversations", &reuse()).await;

    assert_eq!(error_code(&running), "git_busy");
    barriers.release(Point::AfterClaimAdmission);
    server.stop();
}
