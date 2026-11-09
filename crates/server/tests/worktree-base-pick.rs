#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::{ConversationId, ProjectId};
use serde_json::{Value, json};

use support::client::Client;
use support::server::TestServer;
use support::workspace::{error_code, git, home, make_repo, open_project};

async fn chat_on(client: &Client, project: ProjectId, base: &str) -> support::client::HttpReply {
    let body = json!({
        "conversation_id": ConversationId::new_v7(),
        "project_id": project,
        "mode": "worktree",
        "base": base,
    });

    client.post("/v1/conversations", &body).await
}

/* bare origin contains main and feature branches */
fn with_origin(root: &Path, repo: &Path) -> std::path::PathBuf {
    let origin = root.join("origin.git");

    git(root, &["init", "-q", "--bare", "-b", "main", "origin.git"]);
    git(repo, &["remote", "add", "origin", origin.to_str().unwrap()]);
    git(repo, &["push", "-q", "origin", "main"]);
    git(repo, &["checkout", "-q", "-b", "feature"]);
    std::fs::write(repo.join("f.txt"), "f\n").unwrap();
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "-m", "feature work"]);
    git(repo, &["push", "-q", "-u", "origin", "feature"]);
    git(repo, &["checkout", "-q", "main"]);

    origin
}

#[tokio::test]
async fn the_base_list_names_local_and_remote_branches_and_marks_current() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    with_origin(dir.path(), &repo);

    let project = open_project(&client, &repo).await;
    let reply = client.get(&format!("/v1/projects/{project}/bases")).await;
    let list = reply.value();
    let names: Vec<&str> = list["bases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|base| base["name"].as_str().unwrap())
        .collect();

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(list["current"], "main");
    assert_eq!(list["detached"], false);
    assert!(names.contains(&"feature") && names.contains(&"origin/feature"));
    assert!(!names.iter().any(|name| name.ends_with("/HEAD")));
}

#[tokio::test]
async fn a_base_branch_starts_the_worktree_and_a_detached_head_no_longer_blocks() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    git(repo.as_path(), &["branch", "develop"]);
    git(&repo, &["checkout", "-q", "develop"]);
    std::fs::write(repo.join("d.txt"), "d\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "develop work"]);
    git(&repo, &["checkout", "-q", "--detach", "main"]);

    let project = open_project(&client, &repo).await;
    let reply = chat_on(&client, project, "develop").await;
    let created = reply.value();
    let folder = Path::new(created["cwd"].as_str().unwrap());

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert!(folder.join("d.txt").exists(), "starts from develop");

    let listed = client
        .get(&format!("/v1/worktrees?project_id={project}"))
        .await;

    assert_eq!(listed.value()["worktrees"][0]["base_branch"], "develop");
    assert_eq!(
        error_code(&chat_on(&client, project, "--upload-pack=x").await),
        "invalid"
    );
    assert_eq!(
        error_code(&chat_on(&client, project, "nope").await),
        "invalid"
    );
}

#[tokio::test]
async fn a_remote_base_is_fetched_first_and_a_failed_fetch_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let origin = with_origin(dir.path(), &repo);
    let project = open_project(&client, &repo).await;
    let other = dir.path().join("other");

    git(
        dir.path(),
        &["clone", "-q", origin.to_str().unwrap(), "other"],
    );
    git(&other, &["checkout", "-q", "feature"]);
    std::fs::write(other.join("later.txt"), "later\n").unwrap();
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-q", "-m", "pushed elsewhere"]);
    git(&other, &["push", "-q", "origin", "feature"]);

    let fresh: Value = chat_on(&client, project, "origin/feature").await.value();
    let folder = Path::new(fresh["cwd"].as_str().unwrap());

    assert_eq!(fresh["base_fetch"]["outcome"], "fetched");
    assert!(
        folder.join("later.txt").exists(),
        "branched from the remote tip"
    );

    git(
        &repo,
        &["remote", "set-url", "origin", "/nonexistent/origin.git"],
    );

    let offline = chat_on(&client, project, "origin/feature").await.value();

    assert_eq!(offline["base_fetch"]["outcome"], "fell_back");
    assert!(
        offline["base_fetch"]["reason"]
            .as_str()
            .unwrap()
            .contains("local copy")
    );
    assert!(
        !Path::new(offline["cwd"].as_str().unwrap())
            .join("later.txt")
            .exists(),
        "a failed fetch uses feature's local branch, never its stale tracking ref"
    );

    git(&repo, &["branch", "-D", "feature"]);

    let unavailable = chat_on(&client, project, "origin/feature").await;

    assert_eq!(error_code(&unavailable), "invalid", "{}", unavailable.body);
    assert!(
        unavailable.value()["message"]
            .as_str()
            .unwrap()
            .contains("local branch")
    );
}

#[tokio::test]
async fn a_replayed_create_returns_the_same_fetch_warning() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    with_origin(dir.path(), &repo);

    let project = open_project(&client, &repo).await;

    git(
        &repo,
        &["remote", "set-url", "origin", "/nonexistent/origin.git"],
    );

    let body = json!({
        "conversation_id": ConversationId::new_v7(),
        "project_id": project,
        "mode": "worktree",
        "base": "origin/feature",
    });
    let first = client.post("/v1/conversations", &body).await.value();
    let again = client.post("/v1/conversations", &body).await.value();

    assert_eq!(first["base_fetch"]["outcome"], "fell_back");
    assert_eq!(again["replayed"], true);
    assert_eq!(again["base_fetch"], first["base_fetch"]);
}
