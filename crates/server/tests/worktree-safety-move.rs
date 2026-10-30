#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use serde_json::json;

use support::server::TestServer;
use support::workspace::{
    error_code, git, home, make_repo, new_chat, only, open_project, worktree_chat, worktrees,
};

#[tokio::test]
async fn an_untracked_file_keeps_the_worktree_and_force_leaves_a_recovery_ref() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (_, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap());
    let id = created["worktree_id"].as_str().unwrap().to_owned();

    std::fs::write(folder.join("scratch.txt"), "mine\n").unwrap();
    std::fs::write(folder.join("done.txt"), "done\n").unwrap();
    git(folder, &["add", "done.txt"]);
    git(folder, &["commit", "-qm", "unpushed work"]);

    let head = git(folder, &["rev-parse", "HEAD"]);
    let kept = client
        .post(&format!("/v1/worktrees/{id}/remove"), &json!({}))
        .await
        .value();

    assert_eq!(kept["outcome"], "kept");
    assert_eq!(
        kept["reasons"],
        json!(["uncommitted_changes", "unpushed_commits"])
    );

    let wrong = client
        .post(
            &format!("/v1/worktrees/{id}/force-remove"),
            &json!({ "uncommitted": 0, "unpushed": 1, "confirmation": git(folder, &["branch", "--show-current"]) }),
        )
        .await;

    assert_eq!(error_code(&wrong), "confirm_required");
    assert!(folder.exists());

    let forced = client
        .post(
            &format!("/v1/worktrees/{id}/force-remove"),
            &json!({ "uncommitted": 1, "unpushed": 1, "confirmation": git(folder, &["branch", "--show-current"]) }),
        )
        .await;

    assert_eq!(forced.status, 200, "{}", forced.body);

    let reference = forced.value()["recovery_ref"].as_str().unwrap().to_owned();

    assert_eq!(reference, format!("refs/markhor/recovery/{id}"));
    assert_eq!(git(&repo, &["rev-parse", &reference]), head);
    assert!(!folder.exists());
}

#[tokio::test]
async fn a_chat_moves_to_the_local_checkout_and_back_into_a_new_worktree() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap());

    std::fs::write(folder.join("README.md"), "hello\nedited\n").unwrap();
    std::fs::write(folder.join("new.txt"), "new\n").unwrap();
    std::fs::write(repo.join("README.md"), "hello\nlocal change\n").unwrap();

    let clash = client
        .post(
            &format!("/v1/conversations/{chat}/move-to-local"),
            &json!({}),
        )
        .await;

    assert_eq!(error_code(&clash), "file_conflict");
    assert!(folder.exists(), "a refused move changes nothing");

    git(&repo, &["checkout", "--", "README.md"]);

    let moved = client
        .post(
            &format!("/v1/conversations/{chat}/move-to-local"),
            &json!({}),
        )
        .await;

    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(moved.value()["cwd"], json!(repo.to_str().unwrap()));
    assert!(!folder.exists());
    assert_eq!(
        std::fs::read_to_string(repo.join("README.md")).unwrap(),
        "hello\nedited\n"
    );
    assert!(repo.join("new.txt").exists());
    assert!(
        worktrees(&client, project).await["worktrees"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let again = client
        .post(
            &format!("/v1/conversations/{chat}/move-to-worktree"),
            &json!({}),
        )
        .await;

    assert_eq!(again.status, 200, "{}", again.body);

    let target = again.value()["cwd"].as_str().unwrap().to_owned();

    assert!(target.contains(".markhor-worktrees"), "{target}");
    assert_eq!(
        std::fs::read_to_string(Path::new(&target).join("README.md")).unwrap(),
        "hello\nedited\n"
    );
    assert!(Path::new(&target).join("new.txt").exists());
    assert_eq!(
        git(&repo, &["status", "--porcelain"]),
        "",
        "the checkout is clean again"
    );
    assert_eq!(
        only(&worktrees(&client, project).await)["path"],
        json!(target)
    );

    let twice = client
        .post(
            &format!("/v1/conversations/{chat}/move-to-worktree"),
            &json!({}),
        )
        .await;

    assert_eq!(error_code(&twice), "invalid");
}

#[tokio::test]
async fn an_in_folder_chat_with_no_changes_still_moves() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, reply) = new_chat(&client, project, "in_folder").await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    let moved = client
        .post(
            &format!("/v1/conversations/{chat}/move-to-worktree"),
            &json!({}),
        )
        .await;

    assert_eq!(moved.status, 200, "{}", moved.body);
}
