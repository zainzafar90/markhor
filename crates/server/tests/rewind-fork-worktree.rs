#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::bookmark::block_id;
use support::flow::{send_new, wait_status};
use support::rewind::fork;
use support::server::TestServer;
use support::workspace::{git, home, make_repo, new_chat, open_project, worktree_chat, worktrees};

#[tokio::test]
async fn archiving_a_source_keeps_the_folder_while_a_fork_runs() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let turn = send_new(&client, chat, "source").await;

    wait_status(&client, chat, turn, CommandStatus::Completed).await;

    let copy = ConversationId::new_v7();

    assert_eq!(fork(&client, chat, copy, &block_id(turn)).await.status, 201);

    let running = send_new(&client, copy, "[fake:hang]").await;

    wait_status(&client, copy, running, CommandStatus::Running).await;

    let reply = client
        .post(
            &format!("/v1/conversations/{chat}/archive"),
            &json!({"remove_worktree": true}),
        )
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["worktree"]["outcome"], "kept");
    assert!(
        reply.value()["worktree"]["reasons"]
            .as_array()
            .unwrap()
            .contains(&json!("run_active"))
    );
    assert!(Path::new(created["cwd"].as_str().unwrap()).is_dir());
    server.stop();
}

#[tokio::test]
async fn automatic_cleanup_keeps_a_merged_source_folder_for_an_open_fork() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap());

    std::fs::write(folder.join("feature.txt"), "feature\n").unwrap();
    git(folder, &["add", "-A"]);
    git(folder, &["commit", "-qm", "feature"]);

    let turn = send_new(&client, chat, "source").await;

    wait_status(&client, chat, turn, CommandStatus::Completed).await;

    let copy = ConversationId::new_v7();

    assert_eq!(fork(&client, chat, copy, &block_id(turn)).await.status, 201);

    let branch = git(folder, &["branch", "--show-current"]);

    git(&repo, &["merge", "-q", "--ff-only", &branch]);
    worktrees(&client, project).await;
    client
        .post(&format!("/v1/conversations/{chat}/archive"), &json!({}))
        .await;
    worktrees(&client, project).await;

    assert!(folder.is_dir(), "the open fork still owns this folder");
    server.stop();
}

#[tokio::test]
async fn a_run_at_the_project_root_does_not_keep_a_worktree_below_it() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let (root, reply) = new_chat(&client, project, "in_folder").await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    let running = send_new(&client, root, "[fake:hang]").await;

    wait_status(&client, root, running, CommandStatus::Running).await;

    let reply = client
        .post(
            &format!("/v1/conversations/{chat}/archive"),
            &json!({"remove_worktree": true}),
        )
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        reply.value()["worktree"]["outcome"],
        "removed",
        "{}",
        reply.body
    );
    assert!(!Path::new(created["cwd"].as_str().unwrap()).exists());
    server.stop();
}
