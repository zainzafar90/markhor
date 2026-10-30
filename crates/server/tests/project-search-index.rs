#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::project_search::{found, paths, repo_chat, start, warmed};
use support::workspace::git;

#[tokio::test]
async fn warming_a_chat_reports_its_index_and_never_waits_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, _) = repo_chat(&client, &server, "site").await;
    let path = format!("/v1/conversations/{chat}/project-search/warm");
    let first = client.post(&path, &json!({})).await;

    assert_eq!(first.status, 200, "{}", first.body);
    assert!(["indexing", "ready"].contains(&first.value()["state"].as_str().unwrap()));

    warmed(&client, chat).await;

    assert_eq!(
        client.post(&path, &json!({})).await.value()["state"],
        "ready"
    );
}

#[tokio::test]
async fn warming_an_unknown_chat_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let path = format!(
        "/v1/conversations/{}/project-search/warm",
        ConversationId::new_v7()
    );

    assert_eq!(client.post(&path, &json!({})).await.status, 404);
}

#[tokio::test]
async fn an_indexed_search_sees_edits_new_files_and_deletes_made_after_indexing() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, repo) = repo_chat(&client, &server, "site").await;

    std::fs::write(repo.join("keep.txt"), "needle one\n").unwrap();
    std::fs::write(repo.join("edit.txt"), "plain\n").unwrap();
    std::fs::write(repo.join("gone.txt"), "needle gone\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "files"]);
    warmed(&client, chat).await;

    std::fs::write(repo.join("edit.txt"), "plain\nneedle edited\n").unwrap();
    std::fs::write(repo.join("fresh.txt"), "needle fresh\n").unwrap();
    std::fs::remove_file(repo.join("gone.txt")).unwrap();

    let results = found(&client, chat, "q=needle").await;

    assert_eq!(paths(&results), ["edit.txt", "fresh.txt", "keep.txt"]);
    assert_eq!(results.files[0].hits[0].line, 2);
    assert!(!results.indexing);
}

#[tokio::test]
async fn an_indexed_search_keeps_the_scope_rules_of_the_git_path() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, repo) = repo_chat(&client, &server, "site").await;

    std::fs::write(repo.join(".gitignore"), "*.log\n").unwrap();
    std::fs::write(repo.join("tracked.txt"), "needle two\n").unwrap();
    std::fs::write(repo.join("debug.log"), "needle ignored\n").unwrap();
    std::fs::write(repo.join("blob.bin"), b"needle\0binary").unwrap();
    std::fs::write(outside.path().join("secret.txt"), "needle secret\n").unwrap();
    std::os::unix::fs::symlink(outside.path().join("secret.txt"), repo.join("link.txt")).unwrap();
    std::fs::create_dir_all(repo.join(".markhor-worktrees/w")).unwrap();
    std::fs::write(repo.join(".markhor-worktrees/w/a.txt"), "needle tree\n").unwrap();
    git(&repo, &["add", "tracked.txt", ".gitignore"]);
    warmed(&client, chat).await;

    let results = found(&client, chat, "q=needle").await;

    assert_eq!(paths(&results), ["tracked.txt"]);
    assert!(!results.indexing);
}

#[tokio::test]
async fn a_plain_folder_index_respects_gitignore_too() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let chat = ConversationId::new_v7();
    let created = client
        .post("/v1/conversations", &json!({ "conversation_id": chat }))
        .await
        .value();
    let cwd = PathBuf::from(created["cwd"].as_str().unwrap());

    std::fs::write(cwd.join(".gitignore"), "skip/\n").unwrap();
    std::fs::create_dir_all(cwd.join("skip")).unwrap();
    std::fs::write(cwd.join("skip/a.txt"), "needle skipped\n").unwrap();
    std::fs::write(cwd.join("seen.txt"), "needle seen\n").unwrap();
    warmed(&client, chat).await;

    let results = found(&client, chat, "q=needle").await;

    assert_eq!(paths(&results), ["seen.txt"]);
    assert!(!results.indexing);
}

#[tokio::test]
async fn a_file_at_the_per_file_cap_says_more_is_at_least_that_many() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, repo) = repo_chat(&client, &server, "site").await;

    std::fs::write(repo.join("many.txt"), "needle\n".repeat(250)).unwrap();
    std::fs::write(repo.join("some.txt"), "needle\n".repeat(100)).unwrap();

    for indexed in [false, true] {
        if indexed {
            warmed(&client, chat).await;
        }

        let results = found(&client, chat, "q=needle").await;
        let many = &results.files[0];
        let some = &results.files[1];

        assert_eq!(
            (many.path.as_str(), many.more, many.more_capped),
            ("many.txt", 180, true)
        );
        assert_eq!(
            (some.path.as_str(), some.more, some.more_capped),
            ("some.txt", 80, false)
        );
    }
}
