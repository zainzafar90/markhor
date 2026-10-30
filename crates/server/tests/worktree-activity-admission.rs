#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::ids::ScriptRunId;
use serde_json::json;

use support::control::reached;
use support::flow::send_new;
use support::server::TestServer;
use support::terminal::Shell;
use support::workspace::{error_code, home, make_repo, new_chat, open_project, worktree_chat};

#[tokio::test]
async fn rename_refuses_an_active_agent() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let id = created["worktree_id"].as_str().unwrap();

    barriers.arm(Point::AfterClaimAdmission);
    send_new(&client, chat, "[fake:hang]").await;
    reached(&barriers, Point::AfterClaimAdmission).await;

    let renamed = client
        .post(
            &format!("/v1/worktrees/{id}/rename-branch"),
            &json!({ "branch": "unsafe" }),
        )
        .await;

    assert_eq!(error_code(&renamed), "run_active");
    barriers.release(Point::AfterClaimAdmission);
    server.stop();
}

#[tokio::test]
async fn rename_and_move_refuse_a_running_script() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let id = created["worktree_id"].as_str().unwrap();
    let run = ScriptRunId::new_v7();
    let configured = client
        .post(
            &format!("/v1/projects/{project}/scripts"),
            &json!({ "scripts": [{ "name": "dev", "command": "sleep 30", "timeout_secs": 60 }] }),
        )
        .await;

    assert_eq!(configured.status, 200, "{}", configured.body);

    let started = client
        .post(
            &format!("/v1/conversations/{chat}/script-runs"),
            &json!({ "run_id": run, "name": "dev" }),
        )
        .await;

    assert_eq!(started.status, 201, "{}", started.body);

    let renamed = client
        .post(
            &format!("/v1/worktrees/{id}/rename-branch"),
            &json!({ "branch": "unsafe" }),
        )
        .await;
    let moved = client
        .post(
            &format!("/v1/conversations/{chat}/move-to-local"),
            &json!({}),
        )
        .await;

    assert_eq!(error_code(&renamed), "run_active");
    assert_eq!(error_code(&moved), "run_active");
    assert!(Path::new(created["cwd"].as_str().unwrap()).exists());
    client
        .post(&format!("/v1/script-runs/{run}/stop"), &json!({}))
        .await;
    server.stop();
}

#[tokio::test]
async fn a_terminal_from_the_project_checkout_blocks_worktree_rename() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = support::terminal_world::terminal_client(&server);
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (_, created) = worktree_chat(&client, project).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;
    let id = created["worktree_id"].as_str().unwrap();
    let shell = Shell::start(&client, chat).await;
    let renamed = client
        .post(
            &format!("/v1/worktrees/{id}/rename-branch"),
            &json!({ "branch": "unsafe" }),
        )
        .await;

    assert_eq!(error_code(&renamed), "run_active");
    shell.close(&client).await;
    server.stop();
}
