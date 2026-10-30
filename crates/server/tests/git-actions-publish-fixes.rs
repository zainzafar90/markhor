#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::client::{Client, HttpReply};
use support::flow::{journal, of_type};
use support::git_actions::{refusing_remote, repo_with_remote, serve_with_gh, write_hook};
use support::git_world::folder_of;
use support::server::TestServer;
use support::workspace::{error_code, git, new_chat, open_project, worktree_chat};

async fn publish(client: &Client, chat: ConversationId, body: Value) -> HttpReply {
    client
        .post(&format!("/v1/conversations/{chat}/publish"), &body)
        .await
}

fn start() -> (tempfile::TempDir, TestServer) {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    (dir, server)
}

#[tokio::test]
async fn the_pr_body_is_not_empty_when_the_template_made_the_commit() {
    let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let world = serve_with_gh(data.path(), root.path()).await;
    let client = &world.binary.client;
    let (chat, created) = worktree_chat(client, world.project).await;

    std::fs::write(folder_of(&created).join("page.html"), "<h1>hi</h1>\n").unwrap();

    let reply = publish(client, chat, json!({})).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(
        world.gh.body().contains("- page.html"),
        "{}",
        world.gh.body()
    );
}

#[tokio::test]
async fn publish_asks_before_it_switches_the_project_folder() {
    let (_data, server) = start();
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;

    std::fs::write(repo.join("notes.md"), "notes\n").unwrap();

    let asked = publish(&client, chat, json!({})).await;

    assert_eq!(
        (asked.status, error_code(&asked)),
        (409, "confirm_required".to_owned())
    );
    assert!(
        asked.value()["message"]
            .as_str()
            .unwrap()
            .contains("from main to markhor/")
    );
    assert_eq!(git(&repo, &["branch", "--show-current"]), "main");
    assert_eq!(
        support::workspace::worktrees(&client, project).await["worktrees"],
        json!([]),
        "declining leaves no branch record"
    );
    assert_eq!(
        publish(&client, chat, json!({ "confirmed": true }))
            .await
            .status,
        200
    );
}

#[tokio::test]
async fn publish_pushes_to_the_only_remote_even_when_it_is_not_origin() {
    let (_data, server) = start();
    let client = server.client();
    let (repo, bare) = repo_with_remote(&server, "backup");
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;

    std::fs::write(folder_of(&created).join("a.txt"), "a\n").unwrap();

    let reply = publish(&client, chat, json!({})).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let branch = reply.value()["branch"].as_str().unwrap().to_owned();

    assert_eq!(
        git(&bare, &["rev-parse", &branch]),
        reply.value()["commit"].as_str().unwrap()
    );
}

#[tokio::test]
async fn a_failing_pre_commit_hook_is_hook_failed_and_its_output_is_in_the_detail() {
    let (_data, server) = start();
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;

    write_hook(
        &repo,
        "pre-commit",
        "echo 'lint: no semicolons'; echo 'bad thing' >&2; exit 1",
    );
    std::fs::write(folder_of(&created).join("a.txt"), "a\n").unwrap();

    let reply = publish(&client, chat, json!({})).await;
    let body = reply.value();

    assert_eq!(
        (reply.status, error_code(&reply)),
        (422, "hook_failed".to_owned()),
        "{}",
        reply.body
    );
    assert!(!body["message"].as_str().unwrap().contains("lint"));
    assert!(
        body["detail"]
            .as_str()
            .unwrap()
            .contains("lint: no semicolons")
    );
    assert!(body["detail"].as_str().unwrap().contains("bad thing"));
}

#[tokio::test]
async fn a_credential_refusal_is_git_auth_failed_and_no_token_is_in_the_reply() {
    let (_data, server) = start();
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;

    git(&repo, &["remote", "set-url", "origin", &refusing_remote()]);
    std::fs::write(folder_of(&created).join("a.txt"), "a\n").unwrap();

    let reply = publish(&client, chat, json!({})).await;

    assert_eq!(
        (reply.status, error_code(&reply)),
        (502, "git_auth_failed".to_owned()),
        "{}",
        reply.body
    );
    assert!(!reply.body.contains("ghp_SECRET"), "{}", reply.body);
}

#[tokio::test]
async fn progress_is_journaled_per_phase_for_every_device() {
    let (_data, server) = start();
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;

    std::fs::write(folder_of(&created).join("a.txt"), "a\n").unwrap();
    assert_eq!(publish(&client, chat, json!({})).await.status, 200);

    let events = journal(&client).await;
    let seen: Vec<(String, String)> = of_type(&events, "git.progress")
        .iter()
        .map(|event| {
            let data = serde_json::to_value(event).unwrap()["data"].clone();

            (
                data["phase"].as_str().unwrap().to_owned(),
                data["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let want = [
        ("commit", "started"),
        ("commit", "done"),
        ("push", "started"),
        ("push", "done"),
    ];

    for pair in want {
        assert!(
            seen.contains(&(pair.0.to_owned(), pair.1.to_owned())),
            "{seen:?}"
        );
    }
}
