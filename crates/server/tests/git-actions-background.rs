#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::Adapter;
use markhor_contract::command::CommandStatus;
use serde_json::json;

use support::flow::{send_new, wait_status};
use support::git_actions::{git_post, repo_with_remote, write_hook};
use support::recovery::database;
use support::server::TestServer;
use support::workspace::{error_code, git, new_chat, open_project};

#[tokio::test]
async fn native_background_ownership_blocks_git_after_foreground_completion() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;
    let (other, _) = new_chat(&client, project, "in_folder").await;
    let command = send_new(&client, chat, "park").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;
    assert_eq!(adapter.warm_chats(), vec![chat]);
    adapter.mark_warm_busy(chat, true);

    for target in [chat, other] {
        for (action, body) in [
            ("commit", json!({ "confirmed": true })),
            ("branch", json!({ "name": "unsafe" })),
        ] {
            let reply = git_post(&client, target, action, &body).await;

            assert_eq!(error_code(&reply), "run_active", "{}", reply.body);
        }
    }

    assert_eq!(adapter.warm_chats(), vec![chat]);
    assert_eq!(git(&repo, &["branch", "--show-current"]), "main");
}

#[tokio::test]
async fn git_retires_idle_native_owners_before_an_autonomous_wakeup_can_overlap() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;
    let command = send_new(&client, chat, "park").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;
    assert_eq!(adapter.warm_chats(), vec![chat]);

    let reply = git_post(&client, chat, "branch", &json!({ "name": "safe" })).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(
        adapter.warm_chats().is_empty(),
        "an owner can still wake during git"
    );
    assert_eq!(git(&repo, &["branch", "--show-current"]), "safe");
}

#[tokio::test]
async fn native_ownership_survives_until_teardown_even_without_a_warm_entry() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;

    database(dir.path()).execute(
        "INSERT INTO warm_processes (conversation_id, process_group, start_marker) VALUES (?1, 42, 'owned')",
        [chat.to_string()],
    ).unwrap();

    let reply = git_post(&client, chat, "branch", &json!({ "name": "unsafe" })).await;

    assert_eq!(error_code(&reply), "run_active", "{}", reply.body);
    assert_eq!(git(&repo, &["branch", "--show-current"]), "main");
}

#[tokio::test]
async fn idle_native_owners_are_retired_before_git_enters_a_hook() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;
    let command = send_new(&client, chat, "park").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;
    assert_eq!(adapter.warm_chats(), vec![chat]);

    let started = dir.path().join("hook-started");
    let release = dir.path().join("hook-release");

    write_hook(
        &repo,
        "pre-commit",
        &format!(
            "touch '{}'; while [ ! -f '{}' ]; do sleep 0.05; done",
            started.display(),
            release.display()
        ),
    );
    std::fs::write(repo.join("a.txt"), "a").unwrap();

    let commit = tokio::spawn(async move {
        git_post(&client, chat, "commit", &json!({ "confirmed": true })).await
    });

    for _ in 0..1000 {
        if started.exists() {
            break;
        }

        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }

    let owners = adapter.warm_chats();

    std::fs::write(release, "").unwrap();
    assert!(started.exists(), "git never entered the hook");
    assert!(
        owners.is_empty(),
        "native ownership overlapped the git hook"
    );
    assert_eq!(commit.await.unwrap().status, 200);
}
