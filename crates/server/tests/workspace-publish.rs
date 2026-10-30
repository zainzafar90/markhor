#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::git::PublishReply;
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::client::Client;
use support::flow::{journal, of_type};
use support::server::TestServer;
use support::workspace::{error_code, git, home, make_repo, new_chat, open_project, worktree_chat};

/* a project with a local bare origin */
fn repo_with_remote(server: &TestServer) -> (PathBuf, PathBuf) {
    let home = home(server);
    let bare = home.join("remote.git");

    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare", "-b", "main"]);

    let repo = make_repo(&home.join("site"));

    git(&repo, &["remote", "add", "origin", bare.to_str().unwrap()]);
    git(&repo, &["push", "-q", "-u", "origin", "main"]);

    (repo, bare)
}

async fn publish(client: &Client, chat: ConversationId, body: Value) -> support::client::HttpReply {
    client
        .post(&format!("/v1/conversations/{chat}/publish"), &body)
        .await
}

#[tokio::test]
async fn publish_commits_pushes_and_converges_on_retry() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (repo, bare) = repo_with_remote(&server);
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap()).to_path_buf();

    assert_eq!(
        error_code(&publish(&client, chat, json!({})).await),
        "no_changes"
    );

    std::fs::write(folder.join("page.html"), "<h1>hi</h1>\n").unwrap();

    let first = publish(&client, chat, json!({})).await;

    assert_eq!(first.status, 200, "{}", first.body);

    let reply: PublishReply = first.json();

    assert_eq!(reply.pr_url, None, "not a GitHub remote");
    assert_eq!(reply.published_repo_url, None);
    assert_eq!(git(&bare, &["rev-parse", &reply.branch]), reply.commit);
    assert_eq!(
        git(&folder, &["log", "-1", "--format=%B"]),
        "New chat\n\n- page.html",
        "the template message"
    );

    let again: PublishReply = publish(&client, chat, json!({})).await.json();

    assert_eq!(again, reply, "a retry changes nothing");
    assert_eq!(
        of_type(&journal(&client).await, "worktree.published").len(),
        1
    );

    let list = support::workspace::wait_worktree_counts(&client, project, 0, 0).await;

    assert_eq!(list["worktrees"][0]["unpushed"], json!(0));
    assert_eq!(
        error_code(&publish(&client, chat, json!({ "message": "  " })).await),
        "invalid"
    );
}

#[tokio::test]
async fn an_in_folder_chat_gets_its_own_branch_record() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (repo, bare) = repo_with_remote(&server);
    let project = open_project(&client, &repo).await;
    let (chat, created) = new_chat(&client, project, "in_folder").await;

    assert_eq!(created.status, 201);
    std::fs::write(repo.join("notes.md"), "notes\n").unwrap();

    let reply = publish(
        &client,
        chat,
        json!({ "message": "Add notes", "confirmed": true }),
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let reply: PublishReply = reply.json();

    assert_eq!(git(&repo, &["branch", "--show-current"]), reply.branch);
    assert_eq!(
        git(&bare, &["log", "-1", "--format=%s", &reply.branch]),
        "Add notes"
    );

    let list = support::workspace::worktrees(&client, project).await;

    assert_eq!(list["worktrees"][0]["kind"], "branch");
    assert_eq!(
        list["worktrees"][0]["worktree_id"],
        json!(reply.worktree_id)
    );
    assert_eq!(
        publish(&client, chat, json!({}))
            .await
            .json::<PublishReply>(),
        reply
    );
}

#[tokio::test]
async fn a_push_the_remote_refuses_is_push_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (repo, bare) = repo_with_remote(&server);
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap()).to_path_buf();

    std::fs::write(folder.join("a.txt"), "a\n").unwrap();

    let reply: PublishReply = publish(&client, chat, json!({})).await.json();
    let other = home(&server).join("other");

    git(
        &home(&server),
        &[
            "clone",
            "-q",
            bare.to_str().unwrap(),
            other.to_str().unwrap(),
        ],
    );
    git(&other, &["checkout", "-q", &reply.branch]);
    std::fs::write(other.join("b.txt"), "b\n").unwrap();
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-q", "-m", "elsewhere"]);
    git(&other, &["push", "-q", "origin", &reply.branch]);
    std::fs::write(folder.join("c.txt"), "c\n").unwrap();

    let refused = publish(&client, chat, json!({})).await;

    assert_eq!(
        (refused.status, error_code(&refused)),
        (409, "push_rejected".to_owned())
    );
}
