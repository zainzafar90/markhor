#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter, HANG_DIRECTIVE};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::{Value, json};

use support::flow::{send_new, wait_status};
use support::server::TestServer;
use support::workspace::{
    error_code, git, home, make_repo, new_chat, only, open_project, wait_worktree_counts,
    worktree_chat, worktrees,
};

async fn remove(client: &support::client::Client, list: &Value) -> Value {
    let id = only(list)["worktree_id"].as_str().unwrap().to_owned();
    let reply = client
        .post(&format!("/v1/worktrees/{id}/remove"), &json!({}))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

#[tokio::test]
async fn worktree_chat_gets_its_own_branch_and_folder() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let hex = chat.0.simple().to_string();
    let folder = repo.join(".markhor-worktrees").join(chat.to_string());

    assert_eq!(created["cwd"], folder.to_str().unwrap());
    assert!(created["worktree_id"].is_string());
    assert_eq!(
        git(&folder, &["branch", "--show-current"]),
        format!("markhor/{}", &hex[20..])
    );
    assert!(
        std::fs::read_to_string(repo.join(".git/info/exclude"))
            .unwrap()
            .contains(".markhor-worktrees/")
    );
    assert!(!repo.join(".gitignore").exists());
    assert_eq!(
        git(&repo, &["status", "--porcelain"]),
        "",
        "project stays clean"
    );

    let body = json!({ "conversation_id": chat, "project_id": project, "mode": "worktree" });
    let again = client.post("/v1/conversations", &body).await;

    assert_eq!(
        (again.status, again.value()["replayed"].clone()),
        (200, json!(true))
    );

    let other_mode = json!({ "conversation_id": chat, "project_id": project, "mode": "in_folder" });

    assert_eq!(
        error_code(&client.post("/v1/conversations", &other_mode).await),
        "conversation_id_conflict"
    );

    let with_cwd = json!({ "conversation_id": ConversationId::new_v7(), "project_id": project, "cwd": "/tmp" });

    assert_eq!(
        error_code(&client.post("/v1/conversations", &with_cwd).await),
        "invalid"
    );

    let no_project = json!({ "conversation_id": ConversationId::new_v7(), "mode": "worktree" });

    assert_eq!(
        error_code(&client.post("/v1/conversations", &no_project).await),
        "invalid"
    );

    let plain = home(&server).join("plain");

    std::fs::create_dir_all(&plain).unwrap();

    let plain_project = open_project(&client, &plain).await;

    assert_eq!(
        error_code(&new_chat(&client, plain_project, "worktree").await.1),
        "not_a_git_repo"
    );

    git(&repo, &["checkout", "-q", "--detach"]);
    assert_eq!(
        error_code(&new_chat(&client, project, "worktree").await.1),
        "invalid"
    );

    let list = client.get("/v1/conversations").await.value();
    let summary = list["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["conversation_id"] == json!(chat))
        .unwrap()
        .clone();

    assert_eq!(summary["project_id"], json!(project));
    assert_eq!(summary["worktree_id"], created["worktree_id"]);
}

#[tokio::test]
async fn remove_keeps_work_and_reports_every_reason() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap()).to_path_buf();

    std::fs::write(folder.join("new.txt"), "work\n").unwrap();

    let list = wait_worktree_counts(&client, project, 1, 0).await;

    assert_eq!(
        (
            only(&list)["uncommitted"].clone(),
            only(&list)["unpushed"].clone()
        ),
        (json!(1), json!(0))
    );
    assert_eq!(
        remove(&client, &list).await["reasons"],
        json!(["uncommitted_changes"])
    );

    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "work"]);

    let list = wait_worktree_counts(&client, project, 0, 1).await;

    assert_eq!(only(&list)["unpushed"], json!(1));
    assert_eq!(
        remove(&client, &list).await["reasons"],
        json!(["unpushed_commits"])
    );

    git(&folder, &["reset", "-q", "--hard", "HEAD~1"]);

    let running = send_new(&client, chat, &format!("{HANG_DIRECTIVE} hold")).await;

    wait_status(&client, chat, running, CommandStatus::Running).await;
    assert_eq!(
        remove(&client, &list).await["reasons"],
        json!(["run_active"])
    );
    assert!(folder.exists(), "kept means untouched");

    let interrupt = json!({
        "command_id": CommandId::new_v7(),
        "kind": "interrupt",
        "text": "",
        "settings": { "model": null },
        "expected_run_id": adapter.starts().last().unwrap().run_id,
    });
    let path = format!("/v1/conversations/{chat}/commands");

    assert_eq!(client.post(&path, &interrupt).await.status, 201);
    wait_status(&client, chat, running, CommandStatus::Interrupted).await;
    assert_eq!(remove(&client, &list).await["outcome"], "removed");
    assert!(!folder.exists());
    assert_eq!(git(&repo, &["branch", "--list", "markhor/*"]), "");
    assert_eq!(worktrees(&client, project).await["worktrees"], json!([]));
}
