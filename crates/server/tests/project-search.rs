#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::project_search::{found, paths, repo_chat, search, start};
use support::workspace::{error_code, git, home, make_repo, new_chat, open_project, worktree_chat};

#[tokio::test]
async fn a_repo_search_finds_tracked_and_untracked_text_but_not_ignored_binary_or_linked_files() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, repo) = repo_chat(&client, &server, "site").await;

    std::fs::write(repo.join(".gitignore"), "*.log\n").unwrap();
    std::fs::write(repo.join("tracked.txt"), "one\nneedle two\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "more"]);
    std::fs::write(repo.join("fresh.txt"), "NEEDLE fresh\n").unwrap();
    std::fs::write(repo.join("debug.log"), "needle ignored\n").unwrap();
    std::fs::write(repo.join("blob.bin"), b"needle\0binary").unwrap();
    std::fs::write(outside.path().join("secret.txt"), "needle secret\n").unwrap();
    std::os::unix::fs::symlink(outside.path().join("secret.txt"), repo.join("link.txt")).unwrap();
    std::fs::write(repo.join("we ird:name.txt"), "needle odd\n").unwrap();

    let results = found(&client, chat, "q=needle").await;

    assert_eq!(
        paths(&results),
        ["fresh.txt", "tracked.txt", "we ird:name.txt"]
    );
    assert_eq!(results.files[1].hits[0].line, 2);
    assert_eq!(results.files[1].hits[0].text, "needle two");
    assert_eq!(results.root, repo.to_string_lossy());
    assert!(!results.capped && !results.partial);
}

#[tokio::test]
async fn markhor_worktrees_are_not_searched_from_the_project_folder_but_a_worktree_chat_searches_itself()
 {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (in_folder, _) = new_chat(&client, project, "in_folder").await;
    let (in_tree, created) = worktree_chat(&client, project).await;
    let tree = PathBuf::from(created["cwd"].as_str().unwrap());

    std::fs::write(tree.join("only-here.txt"), "needle in tree\n").unwrap();

    assert!(found(&client, in_folder, "q=needle").await.files.is_empty());
    assert_eq!(
        paths(&found(&client, in_tree, "q=needle").await),
        ["only-here.txt"]
    );
}

#[tokio::test]
async fn a_dash_or_shell_syntax_in_the_query_is_searched_as_plain_text() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, repo) = repo_chat(&client, &server, "site").await;
    let marker = repo.join("pwned");

    std::fs::write(repo.join("notes.txt"), "rm -rf x\n$(touch pwned)\n--help\n").unwrap();

    for (query, line) in [
        ("q=-rf%20x", 1),
        ("q=%24%28touch%20pwned%29", 2),
        ("q=--help", 3),
    ] {
        let results = found(&client, chat, query).await;

        assert_eq!(paths(&results), ["notes.txt"], "{query}");
        assert_eq!(results.files[0].hits[0].line, line, "{query}");
    }

    assert!(!marker.exists());
}

#[tokio::test]
async fn a_plain_folder_without_git_is_searched() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let chat = ConversationId::new_v7();
    let created = client
        .post("/v1/conversations", &json!({ "conversation_id": chat }))
        .await
        .value();
    let cwd = PathBuf::from(created["cwd"].as_str().unwrap());

    std::fs::create_dir_all(cwd.join("sub")).unwrap();
    std::fs::write(cwd.join("sub/notes.md"), "# needle\n").unwrap();

    assert_eq!(
        paths(&found(&client, chat, "q=needle").await),
        ["sub/notes.md"]
    );
}

#[tokio::test]
async fn a_bad_regex_is_refused_with_a_message_instead_of_an_empty_answer() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, _) = repo_chat(&client, &server, "site").await;
    let reply = search(&client, chat, "q=%28&regex=true").await;

    assert_eq!(
        (reply.status, error_code(&reply).as_str()),
        (400, "invalid")
    );
    assert!(reply.body.contains("regular expression"), "{}", reply.body);
}

#[tokio::test]
async fn bad_queries_and_filters_are_refused_before_git_runs() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, _) = repo_chat(&client, &server, "site").await;
    let long = "a".repeat(257);

    for params in [
        "q=",
        "q=%20%20",
        &format!("q={long}"),
        "q=x&in=..%2Fother",
        "q=x&in=%2Fetc",
        "q=a%0Ab",
        "q=x&unknown=1",
    ] {
        let reply = search(&client, chat, params).await;

        assert_eq!(reply.status, 400, "{params}: {}", reply.body);
    }
}

#[tokio::test]
async fn the_folder_filter_narrows_the_search_and_cannot_follow_a_link_out() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let (chat, repo) = repo_chat(&client, &server, "site").await;

    std::fs::create_dir_all(repo.join("src/ui")).unwrap();
    std::fs::create_dir_all(repo.join("docs")).unwrap();
    std::fs::write(repo.join("src/ui/a.txt"), "needle\n").unwrap();
    std::fs::write(repo.join("docs/b.txt"), "needle\n").unwrap();
    std::fs::write(outside.path().join("c.txt"), "needle\n").unwrap();
    std::os::unix::fs::symlink(outside.path(), repo.join("escape")).unwrap();

    assert_eq!(
        paths(&found(&client, chat, "q=needle&in=src%2Fui").await),
        ["src/ui/a.txt"]
    );

    let linked = search(&client, chat, "q=needle&in=escape").await;

    assert_eq!(
        (linked.status, error_code(&linked).as_str()),
        (403, "path_outside_home")
    );

    let missing = search(&client, chat, "q=needle&in=nowhere").await;

    assert_eq!(missing.status, 404);
}

#[tokio::test]
async fn an_unknown_chat_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let reply = search(&client, ConversationId::new_v7(), "q=x").await;

    assert_eq!(reply.status, 404);
}
