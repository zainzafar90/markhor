#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use serde_json::{Value, json};
use zenro_adapter_fake::{Barriers, FakeAdapter};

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
    let stray = repo.join(".zenro-worktrees/old-experiment");

    std::fs::create_dir_all(&stray).unwrap();

    let list = worktrees(&client, project).await;

    assert_eq!(list["untracked"][0]["path"], stray.to_str().unwrap());
    assert_eq!(list["untracked"][0]["branch"], Value::Null);

    std::fs::remove_dir_all(created["cwd"].as_str().unwrap()).unwrap();

    let list = worktrees(&client, project).await;

    assert_eq!(list["worktrees"], json!([]));
    assert!(stray.exists(), "never deleted");
    assert!(
        !git(&repo, &["worktree", "list"]).contains(created["cwd"].as_str().unwrap()),
        "pruned"
    );
}

#[tokio::test]
async fn merged_clean_worktrees_are_cleaned_up_automatically() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (_, fresh) = worktree_chat(&client, project).await;
    let (_, merged) = worktree_chat(&client, project).await;
    let folder = Path::new(merged["cwd"].as_str().unwrap()).to_path_buf();

    std::fs::write(folder.join("feature.txt"), "done\n").unwrap();
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "feature"]);

    let branch = git(&folder, &["branch", "--show-current"]);

    git(&repo, &["merge", "-q", "--ff-only", &branch]);

    let list = worktrees(&client, project).await;

    assert_eq!(
        only(&list)["worktree_id"],
        fresh["worktree_id"],
        "fresh one stays"
    );
    assert!(!folder.exists());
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
