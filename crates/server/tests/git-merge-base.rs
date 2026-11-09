#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::git_actions::git_post;
use support::git_world::folder_of;
use support::server::TestServer;
use support::workspace::{git, home, make_repo, open_project, worktree_chat, worktrees};

struct World {
    server: TestServer,
    repo: PathBuf,
    chat: ConversationId,
    folder: PathBuf,
    project: markhor_contract::ids::ProjectId,
}

async fn committed(dir: &std::path::Path) -> World {
    let server = TestServer::start(dir, FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let folder = folder_of(&created);

    std::fs::write(folder.join("feature.txt"), "feature\n").unwrap();
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "feature"]);

    World {
        server,
        repo,
        chat,
        folder,
        project,
    }
}

async fn merge(world: &World, base: &str) -> support::client::HttpReply {
    let client = world.server.client();

    git_post(&client, world.chat, "merge-base", &json!({ "base": base })).await
}

#[tokio::test]
async fn a_worktree_chat_with_no_remote_merges_into_its_base() {
    let dir = tempfile::tempdir().unwrap();
    let world = committed(dir.path()).await;
    let head = git(&world.folder, &["rev-parse", "HEAD"]);
    let reply = merge(&world, "main").await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["done"], true);
    assert_eq!(reply.value()["action"], "merge");
    assert_eq!(git(&world.repo, &["rev-parse", "HEAD"]), head);
    assert!(world.repo.join("feature.txt").exists());

    let listed = worktrees(&world.server.client(), world.project).await;

    assert_eq!(listed["worktrees"][0]["state"], "merged");
    world.server.stop();
}

#[tokio::test]
async fn a_dirty_worktree_or_a_different_base_is_refused_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let world = committed(dir.path()).await;
    let before = git(&world.repo, &["rev-parse", "HEAD"]);
    let stale = merge(&world, "develop").await;

    assert_eq!(stale.status, 400, "{}", stale.body);

    std::fs::write(world.folder.join("scratch.txt"), "x\n").unwrap();

    let dirty = merge(&world, "main").await;

    assert_eq!(dirty.status, 400, "{}", dirty.body);
    assert_eq!(git(&world.repo, &["rev-parse", "HEAD"]), before);
    world.server.stop();
}

#[tokio::test]
async fn a_base_folder_with_changes_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let world = committed(dir.path()).await;

    std::fs::write(world.repo.join("README.md"), "edited\n").unwrap();

    let reply = merge(&world, "main").await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert!(!world.repo.join("feature.txt").exists());
    world.server.stop();
}

#[tokio::test]
async fn a_remote_base_merges_into_its_checked_out_local_branch() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let origin = dir.path().join("origin.git");

    git(
        dir.path(),
        &["init", "-q", "--bare", "-b", "main", "origin.git"],
    );
    git(
        &repo,
        &["remote", "add", "origin", origin.to_str().unwrap()],
    );
    git(&repo, &["push", "-q", "-u", "origin", "main"]);

    let project = open_project(&client, &repo).await;
    let id = ConversationId::new_v7();
    let body = json!({
        "conversation_id": id, "project_id": project, "mode": "worktree", "base": "origin/main",
    });
    let created = client.post("/v1/conversations", &body).await;

    assert_eq!(created.status, 201, "{}", created.body);

    let folder = folder_of(&created.value());

    std::fs::write(folder.join("feature.txt"), "feature\n").unwrap();
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "feature"]);

    let reply = git_post(&client, id, "merge-base", &json!({ "base": "origin/main" })).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(repo.join("feature.txt").exists());
    server.stop();
}

#[tokio::test]
async fn a_deleted_slash_base_never_merges_into_a_look_alike_branch() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    git(&repo, &["branch", "release/v1"]);

    let project = open_project(&client, &repo).await;
    let id = ConversationId::new_v7();
    let body = json!({
        "conversation_id": id, "project_id": project, "mode": "worktree", "base": "release/v1",
    });
    let created = client.post("/v1/conversations", &body).await;

    assert_eq!(created.status, 201, "{}", created.body);

    let folder = folder_of(&created.value());

    std::fs::write(folder.join("feature.txt"), "feature\n").unwrap();
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "feature"]);
    git(&repo, &["branch", "-D", "release/v1"]);
    git(&repo, &["checkout", "-q", "-b", "v1"]);

    let before = git(&repo, &["rev-parse", "HEAD"]);
    let reply = git_post(&client, id, "merge-base", &json!({ "base": "release/v1" })).await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert_eq!(git(&repo, &["rev-parse", "HEAD"]), before);
    server.stop();
}
