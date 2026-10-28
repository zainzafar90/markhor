#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};
use zenro_adapter_fake::{Barriers, FakeAdapter};

use support::client::Client;
use support::server::TestServer;
use support::workspace::{git, home, make_repo, only, open_project, worktree_chat, worktrees};

async fn cleanup(client: &Client, dry_run: bool) -> Value {
    let reply = client
        .post("/v1/worktrees/cleanup", &json!({ "dry_run": dry_run }))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

/* a worktree whose branch is merged into main and whose chat is archived */
async fn merged_and_archived(
    client: &Client,
    repo: &Path,
    project: zenro_contract::ids::ProjectId,
) -> String {
    let (chat, created) = worktree_chat(client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap());

    std::fs::write(folder.join("feature.txt"), "feature\n").unwrap();
    git(folder, &["add", "-A"]);
    git(folder, &["commit", "-qm", "feature"]);

    let branch = git(folder, &["branch", "--show-current"]);

    git(repo, &["merge", "-q", "--ff-only", &branch]);
    client
        .post(&format!("/v1/conversations/{chat}/archive"), &json!({}))
        .await;

    created["cwd"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn a_dry_run_lists_what_would_go_and_the_real_run_removes_it() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let off = client
        .post(
            "/v1/settings/worktrees",
            &json!({ "cleanup_after_merge": false }),
        )
        .await;

    assert_eq!(off.value()["cleanup_after_merge"], false);

    let folder = merged_and_archived(&client, &repo, project).await;
    let held = cleanup(&client, true).await;

    assert!(
        held["removed"].as_array().unwrap().is_empty(),
        "rule off: {held}"
    );

    client
        .post(
            "/v1/settings/worktrees",
            &json!({ "cleanup_after_merge": true }),
        )
        .await;

    let plan = cleanup(&client, true).await;

    assert_eq!(plan["removed"][0]["path"], json!(folder));
    assert_eq!(plan["removed"][0]["reason"], "merged");
    assert!(Path::new(&folder).exists(), "a dry run removes nothing");

    let done = cleanup(&client, false).await;

    assert_eq!(done["removed"].as_array().unwrap().len(), 1);
    assert!(!Path::new(&folder).exists());
}

fn age_everything(path: &Path) {
    std::process::Command::new("find")
        .args([
            path.to_str().unwrap(),
            "-exec",
            "touch",
            "-t",
            "202001010000",
            "{}",
            "+",
        ])
        .status()
        .unwrap();
}

#[tokio::test]
async fn an_idle_rule_removes_only_settled_clean_worktrees() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    std::process::Command::new("git")
        .current_dir(&repo)
        .env("GIT_COMMITTER_DATE", "2020-01-01T00:00:00")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "--amend",
            "--no-edit",
            "--date=2020-01-01T00:00:00",
        ])
        .status()
        .unwrap();

    let project = open_project(&client, &repo).await;
    let (_, open) = worktree_chat(&client, project).await;
    let (settled_chat, settled) = worktree_chat(&client, project).await;

    for created in [&open, &settled] {
        age_everything(Path::new(created["cwd"].as_str().unwrap()));
    }

    client
        .post(
            &format!("/v1/conversations/{settled_chat}/archive"),
            &json!({}),
        )
        .await;
    age_everything(Path::new(settled["cwd"].as_str().unwrap()));

    let off = cleanup(&client, true).await;

    assert!(
        off["removed"].as_array().unwrap().is_empty(),
        "rule is off by default"
    );

    client
        .post("/v1/settings/worktrees", &json!({ "idle_days": 30 }))
        .await;

    let plan = cleanup(&client, true).await;
    let removed = plan["removed"].as_array().unwrap();

    assert_eq!(removed.len(), 1, "{plan}");
    assert_eq!(removed[0]["reason"], "idle");
    assert_eq!(removed[0]["path"], settled["cwd"]);
    assert!(Path::new(open["cwd"].as_str().unwrap()).exists());
}

#[tokio::test]
async fn orphan_folders_wait_an_hour_and_sizes_fill_in_after_the_first_list() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (_, _) = worktree_chat(&client, project).await;
    let stray = repo.join(".zenro-worktrees/stray");

    std::fs::create_dir_all(&stray).unwrap();

    assert!(
        worktrees(&client, project).await["untracked"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    std::process::Command::new("touch")
        .args(["-t", "202001010000", stray.to_str().unwrap()])
        .status()
        .unwrap();

    assert_eq!(
        worktrees(&client, project).await["untracked"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    tokio::time::sleep(Duration::from_millis(500)).await;

    let list = worktrees(&client, project).await;

    assert!(only(&list)["size_bytes"].as_u64().unwrap() > 0, "{list}");
}
