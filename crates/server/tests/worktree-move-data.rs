#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use serde_json::json;

use support::server::TestServer;
use support::workspace::{error_code, git, home, make_repo, open_project, worktree_chat};

#[tokio::test]
async fn move_to_local_preserves_non_utf8_staged_text_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap());
    let bytes = b"hello\nnon-utf8: \xff\n";

    std::fs::write(folder.join("README.md"), bytes).unwrap();
    git(folder, &["add", "README.md"]);

    let moved = client
        .post(
            &format!("/v1/conversations/{chat}/move-to-local"),
            &json!({}),
        )
        .await;

    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(std::fs::read(repo.join("README.md")).unwrap(), bytes);
    assert!(!folder.exists());
}

#[tokio::test]
async fn move_to_local_refuses_ignored_files_before_transferring_edits() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    std::fs::write(repo.join(".gitignore"), ".env\n").unwrap();
    git(&repo, &["add", ".gitignore"]);
    git(&repo, &["commit", "-qm", "ignore environment"]);

    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap());

    std::fs::write(folder.join(".env"), "KEEP=private\n").unwrap();
    std::fs::write(folder.join("README.md"), "worktree edits\n").unwrap();

    let refused = client
        .post(
            &format!("/v1/conversations/{chat}/move-to-local"),
            &json!({}),
        )
        .await;

    assert_eq!(error_code(&refused), "file_conflict", "{}", refused.body);
    assert!(refused.body.contains("ignored files"), "{}", refused.body);
    assert!(folder.exists());
    assert_eq!(
        std::fs::read_to_string(folder.join(".env")).unwrap(),
        "KEEP=private\n"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("README.md")).unwrap(),
        "hello\n"
    );
    assert!(!repo.join(".env").exists());
}
