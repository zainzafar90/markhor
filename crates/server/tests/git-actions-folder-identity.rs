#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use serde_json::json;

use support::control::reached;
use support::flow::send_new;
use support::git_actions::{git_post, repo_with_remote};
use support::server::TestServer;
use support::workspace::{error_code, git, new_chat, open_project, worktree_chat};

#[tokio::test]
async fn a_run_in_a_sibling_subdirectory_blocks_changes_to_the_shared_index() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());

    adapter.push_script(
        Script::new()
            .session()
            .barrier(Point::MidStream)
            .completed(),
    );
    barriers.arm(Point::MidStream);

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let a = repo.join("a");
    let b = repo.join("b");

    std::fs::create_dir(&a).unwrap();
    std::fs::create_dir(&b).unwrap();

    let running_project = open_project(&client, &a).await;
    let changing_project = open_project(&client, &b).await;
    let (running, _) = new_chat(&client, running_project, "in_folder").await;
    let (changing, _) = new_chat(&client, changing_project, "in_folder").await;

    send_new(&client, running, "go").await;
    reached(&barriers, Point::MidStream).await;

    let reply = git_post(&client, changing, "branch", &json!({ "name": "other" })).await;

    barriers.release(Point::MidStream);
    assert_eq!(error_code(&reply), "run_active", "{}", reply.body);
    assert_eq!(git(&repo, &["branch", "--show-current"]), "main");
}

#[tokio::test]
async fn a_removed_worktree_never_redirects_git_actions_to_the_project() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let id = created["worktree_id"].as_str().unwrap();
    let removed = client
        .post(&format!("/v1/worktrees/{id}/remove"), &json!({}))
        .await;

    assert_eq!(removed.value()["outcome"], "removed", "{}", removed.body);

    let reply = git_post(&client, chat, "branch", &json!({ "name": "unintended" })).await;

    assert_eq!(error_code(&reply), "invalid", "{}", reply.body);
    assert_eq!(git(&repo, &["branch", "--show-current"]), "main");
}

#[tokio::test]
async fn retiring_an_in_folder_branch_does_not_retire_the_project_folder() {
    let world = support::git_world::world().await;
    let client = &world.client;
    let (chat, _) = new_chat(client, world.project, "in_folder").await;

    std::fs::write(world.repo.join("a.txt"), "a").unwrap();

    let published = client
        .post(
            &format!("/v1/conversations/{chat}/publish"),
            &json!({ "confirmed": true }),
        )
        .await;

    assert_eq!(published.status, 200, "{}", published.body);

    let branch = published.value()["branch"].as_str().unwrap().to_owned();
    let id = published.value()["worktree_id"]
        .as_str()
        .unwrap()
        .to_owned();

    git(&world.repo, &["checkout", "main"]);
    git(&world.repo, &["merge", "--ff-only", &branch]);

    let removed = client
        .post(&format!("/v1/worktrees/{id}/remove"), &json!({}))
        .await;

    assert_eq!(removed.value()["outcome"], "removed", "{}", removed.body);

    let changed = git_post(client, chat, "branch", &json!({ "name": "next" })).await;

    assert_eq!(changed.status, 200, "{}", changed.body);
    assert_eq!(git(&world.repo, &["branch", "--show-current"]), "next");
}
