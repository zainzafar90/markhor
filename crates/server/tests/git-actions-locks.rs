#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use markhor_contract::command::CommandStatus;
use serde_json::{Value, json};

use support::control::reached;
use support::flow::{command_status, send_new, wait_status};
use support::git_actions::{git_post, repo_with_remote, write_hook};
use support::server::TestServer;
use support::workspace::{error_code, new_chat, open_project, worktree_chat};

fn folder_of(created: &Value) -> PathBuf {
    Path::new(created["cwd"].as_str().unwrap()).to_path_buf()
}

fn holding_adapter() -> (std::sync::Arc<Barriers>, std::sync::Arc<FakeAdapter>) {
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());

    adapter.push_script(
        Script::new()
            .session()
            .text("working")
            .barrier(Point::MidStream)
            .completed(),
    );
    barriers.arm(Point::MidStream);

    (barriers, adapter)
}

#[tokio::test]
async fn git_is_refused_while_a_run_is_active_in_the_chat() {
    let dir = tempfile::tempdir().unwrap();
    let (barriers, adapter) = holding_adapter();
    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let command = send_new(&client, chat, "go").await;

    reached(&barriers, Point::MidStream).await;
    std::fs::write(folder_of(&created).join("a.txt"), "a\n").unwrap();

    for action in ["commit", "push"] {
        let reply = git_post(&client, chat, action, &json!({})).await;

        assert_eq!(error_code(&reply), "run_active", "{action}: {}", reply.body);
    }

    let publish = client
        .post(&format!("/v1/conversations/{chat}/publish"), &json!({}))
        .await;

    assert_eq!(error_code(&publish), "run_active");

    barriers.release(Point::MidStream);
    wait_status(&client, chat, command, CommandStatus::Completed).await;

    let reply = git_post(&client, chat, "commit", &json!({})).await;

    assert_eq!(reply.value()["done"], json!(true), "{}", reply.body);
}

#[tokio::test]
async fn a_run_in_a_chat_sharing_the_folder_also_refuses_git() {
    let dir = tempfile::tempdir().unwrap();
    let (barriers, adapter) = holding_adapter();
    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (running, _) = new_chat(&client, project, "in_folder").await;
    let (other, _) = new_chat(&client, project, "in_folder").await;

    send_new(&client, running, "go").await;
    reached(&barriers, Point::MidStream).await;
    std::fs::write(repo.join("a.txt"), "a\n").unwrap();

    let reply = git_post(&client, other, "commit", &json!({ "confirmed": true })).await;

    assert_eq!(error_code(&reply), "run_active", "{}", reply.body);

    barriers.release(Point::MidStream);
}

#[tokio::test]
async fn a_send_waits_while_a_git_action_runs_and_goes_when_it_ends() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let (started, release) = (
        dir.path().join("hook-started"),
        dir.path().join("hook-release"),
    );
    let script = format!(
        "touch '{}'; while [ ! -f '{}' ]; do sleep 0.05; done",
        started.display(),
        release.display()
    );

    write_hook(&repo, "pre-push", &script);
    std::fs::write(folder_of(&created).join("a.txt"), "a\n").unwrap();

    let publishing = tokio::spawn({
        let client = client.clone();

        async move {
            client
                .post(&format!("/v1/conversations/{chat}/publish"), &json!({}))
                .await
        }
    });

    wait_for(&started).await;

    let command = send_new(&client, chat, "go").await;

    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(
        command_status(&client, chat, command).await,
        CommandStatus::Queued,
        "the queue holds while the push runs"
    );

    std::fs::write(&release, "").unwrap();

    assert_eq!(publishing.await.unwrap().status, 200);
    wait_status(&client, chat, command, CommandStatus::Completed).await;
}

#[tokio::test]
async fn two_commits_pressed_together_make_one_commit() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;

    std::fs::write(folder_of(&created).join("a.txt"), "a\n").unwrap();

    let body = json!({});
    let (first, second) = tokio::join!(
        git_post(&client, chat, "commit", &body),
        git_post(&client, chat, "commit", &body)
    );
    let done: Vec<bool> = [first, second]
        .iter()
        .map(|reply| reply.value()["done"].as_bool().unwrap())
        .collect();

    assert_eq!(done.iter().filter(|done| **done).count(), 1, "{done:?}");
}

async fn wait_for(path: &Path) {
    for _ in 0..200 {
        if path.exists() {
            return;
        }

        tokio::time::sleep(Duration::from_millis(25)).await;
    }

    panic!("{} never appeared", path.display());
}
