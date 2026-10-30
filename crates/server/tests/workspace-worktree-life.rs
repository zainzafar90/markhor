#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use serde_json::{Value, json};

use support::server::TestServer;
use support::workspace::{
    error_code, git, home, make_repo, only, open_project, worktree_chat, worktrees,
};

#[tokio::test]
async fn reconcile_reports_strays_and_retires_missing_folders() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (_, created) = worktree_chat(&client, project).await;
    let stray = repo.join(".markhor-worktrees/old-experiment");

    std::fs::create_dir_all(&stray).unwrap();

    let young = worktrees(&client, project).await;

    assert_eq!(
        young["untracked"],
        json!([]),
        "a young folder gets the grace hour"
    );

    std::process::Command::new("touch")
        .args(["-t", "202001010000", stray.to_str().unwrap()])
        .status()
        .unwrap();

    let list = worktrees(&client, project).await;

    assert_eq!(list["untracked"][0]["path"], stray.to_str().unwrap());
    assert_eq!(list["untracked"][0]["branch"], Value::Null);

    std::fs::remove_dir_all(created["cwd"].as_str().unwrap()).unwrap();

    client
        .post("/v1/worktrees/cleanup", &json!({ "dry_run": false }))
        .await;

    let list = worktrees(&client, project).await;

    assert_eq!(list["worktrees"], json!([]));
    assert!(stray.exists(), "never deleted");
    assert!(
        !git(&repo, &["worktree", "list"]).contains(created["cwd"].as_str().unwrap()),
        "pruned"
    );
}

#[tokio::test]
async fn merged_worktrees_are_marked_while_open_and_removed_once_archived() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (_, fresh) = worktree_chat(&client, project).await;
    let (chat, merged) = worktree_chat(&client, project).await;
    let folder = Path::new(merged["cwd"].as_str().unwrap()).to_path_buf();

    std::fs::write(folder.join("feature.txt"), "done\n").unwrap();
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "feature"]);

    let branch = git(&folder, &["branch", "--show-current"]);

    git(&repo, &["merge", "-q", "--ff-only", &branch]);

    client
        .post("/v1/worktrees/cleanup", &json!({ "dry_run": false }))
        .await;

    let list = worktrees(&client, project).await;
    let states: Vec<Value> = list["worktrees"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["state"].clone())
        .collect();

    assert_eq!(states.len(), 2, "an open chat keeps its folder");
    assert!(states.contains(&json!("merged")));
    assert!(folder.exists());

    client
        .post(&format!("/v1/conversations/{chat}/archive"), &json!({}))
        .await;

    client
        .post("/v1/worktrees/cleanup", &json!({ "dry_run": false }))
        .await;

    let list = worktrees(&client, project).await;

    assert_eq!(only(&list)["worktree_id"], fresh["worktree_id"]);
    assert!(!folder.exists(), "removed once archived");
    assert_eq!(git(&repo, &["branch", "--list", &branch]), "");
}

#[tokio::test]
async fn archive_abandons_and_unarchive_restores_the_worktree() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let archive = format!("/v1/conversations/{chat}/archive");
    let unarchive = format!("/v1/conversations/{chat}/unarchive");
    let archived = client.post(&archive, &json!({})).await.value();

    assert_eq!(
        (archived["archived"].clone(), archived["worktree"].clone()),
        (json!(true), Value::Null)
    );
    assert_eq!(
        only(&worktrees(&client, project).await)["state"],
        "abandoned"
    );
    assert_eq!(
        client.post(&archive, &json!({})).await.value()["replayed"],
        json!(true)
    );

    let hidden = client.get("/v1/conversations").await.value();
    let shown = client.get("/v1/conversations?archived=true").await.value();

    assert_eq!(hidden["conversations"], json!([]));
    assert_eq!(shown["conversations"][0]["archived"], json!(true));
    assert_eq!(
        client.post(&unarchive, &json!({})).await.value()["archived"],
        json!(false)
    );
    assert_eq!(only(&worktrees(&client, project).await)["state"], "active");
    assert_eq!(
        client.post(&unarchive, &json!({})).await.value()["replayed"],
        json!(true)
    );

    std::fs::write(Path::new(created["cwd"].as_str().unwrap()).join("x"), "x").unwrap();

    let kept = client
        .post(&archive, &json!({ "remove_worktree": true }))
        .await
        .value();

    assert_eq!(kept["worktree"]["outcome"], "kept");
    assert_eq!(kept["worktree"]["reasons"], json!(["uncommitted_changes"]));
    assert_eq!(
        only(&worktrees(&client, project).await)["state"],
        "abandoned"
    );

    std::fs::remove_file(Path::new(created["cwd"].as_str().unwrap()).join("x")).unwrap();
    client.post(&unarchive, &json!({})).await;

    let removed = client
        .post(&archive, &json!({ "remove_worktree": true }))
        .await
        .value();

    assert_eq!(removed["worktree"]["outcome"], "removed");
    assert_eq!(worktrees(&client, project).await["worktrees"], json!([]));
    assert_eq!(
        error_code(
            &client
                .post(
                    "/v1/conversations/00000000-0000-7000-8000-000000000000/archive",
                    &json!({})
                )
                .await
        ),
        "not_found"
    );
}
