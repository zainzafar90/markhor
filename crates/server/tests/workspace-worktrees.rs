#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use serde_json::{Value, json};
use zenro_adapter_fake::{Barriers, FakeAdapter, HANG_DIRECTIVE};
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::{CommandId, ConversationId};

use support::flow::{send_new, wait_status};
use support::server::TestServer;
use support::workspace::{
    error_code, git, home, make_repo, new_chat, open_project, worktree_chat, worktrees,
};

fn only(list: &Value) -> &Value {
    let rows = list["worktrees"].as_array().unwrap();

    assert_eq!(rows.len(), 1, "{list}");

    &rows[0]
}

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
    let folder = repo.join(".zenro-worktrees").join(chat.to_string());

    assert_eq!(created["cwd"], folder.to_str().unwrap());
    assert!(created["worktree_id"].is_string());
    assert_eq!(
        git(&folder, &["branch", "--show-current"]),
        format!("zenro/{}", &hex[20..])
    );
    assert!(
        std::fs::read_to_string(repo.join(".git/info/exclude"))
            .unwrap()
            .contains(".zenro-worktrees/")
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

    let list = worktrees(&client, project).await;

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

    let list = worktrees(&client, project).await;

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
    assert_eq!(git(&repo, &["branch", "--list", "zenro/*"]), "");
    assert_eq!(worktrees(&client, project).await["worktrees"], json!([]));
}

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
