#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::{ConversationId, ProjectId};
use serde_json::{Value, json};

use support::client::Client;
use support::server::TestServer;
use support::workspace::{error_code, git, home, make_repo, open_project, worktree_chat};

async fn titled(client: &Client, project: ProjectId, title: &str) -> Value {
    let body = json!({
        "conversation_id": ConversationId::new_v7(),
        "project_id": project,
        "mode": "worktree",
        "title": title,
    });
    let reply = client.post("/v1/conversations", &body).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    reply.value()
}

fn branch_of(created: &Value) -> String {
    git(
        Path::new(created["cwd"].as_str().unwrap()),
        &["branch", "--show-current"],
    )
}

#[tokio::test]
async fn branches_come_from_the_title_with_a_prefix_and_a_collision_suffix() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;

    assert_eq!(
        branch_of(&titled(&client, project, "Fix the Login!").await),
        "markhor/fix-the-login"
    );
    assert_eq!(
        branch_of(&titled(&client, project, "Fix the login").await),
        "markhor/fix-the-login-2"
    );

    let set = client
        .post(
            "/v1/settings/worktrees",
            &json!({ "worktree_branch_prefix": "team/" }),
        )
        .await;

    assert_eq!(set.value()["worktree_branch_prefix"], "team/");
    assert_eq!(
        branch_of(&titled(&client, project, "Other work").await),
        "team/other-work"
    );

    let bad = client
        .post(
            "/v1/settings/worktrees",
            &json!({ "worktree_branch_prefix": "a..b/" }),
        )
        .await;

    assert_eq!(error_code(&bad), "invalid");
}

#[tokio::test]
async fn a_branch_renames_until_it_is_pushed() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (_, created) = worktree_chat(&client, project).await;
    let id = created["worktree_id"].as_str().unwrap().to_owned();
    let folder = Path::new(created["cwd"].as_str().unwrap());
    let renamed = client
        .post(
            &format!("/v1/worktrees/{id}/rename-branch"),
            &json!({ "branch": "my-fix" }),
        )
        .await;

    assert_eq!(renamed.status, 200, "{}", renamed.body);
    assert_eq!(git(folder, &["branch", "--show-current"]), "my-fix");

    let new_id = renamed.value()["worktree_id"].as_str().unwrap().to_owned();
    let listed = client
        .get(&format!("/v1/worktrees?project_id={project}"))
        .await
        .value();

    assert_eq!(listed["worktrees"][0]["branch"], "my-fix");
    assert_eq!(listed["worktrees"].as_array().unwrap().len(), 1);

    let origin = dir.path().join("origin.git");

    git(dir.path(), &["init", "-q", "--bare", "origin.git"]);
    git(
        &repo,
        &["remote", "add", "origin", origin.to_str().unwrap()],
    );
    git(folder, &["push", "-q", "origin", "my-fix"]);

    let pushed = client
        .post(
            &format!("/v1/worktrees/{new_id}/rename-branch"),
            &json!({ "branch": "again" }),
        )
        .await;
    let invalid = client
        .post(
            &format!("/v1/worktrees/{new_id}/rename-branch"),
            &json!({ "branch": "bad name" }),
        )
        .await;

    assert_eq!(error_code(&pushed), "invalid");
    assert_eq!(error_code(&invalid), "invalid");
}

#[tokio::test]
async fn a_kept_worktree_can_be_reused_once_and_a_busy_one_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (old_chat, created) = worktree_chat(&client, project).await;
    let id = created["worktree_id"].as_str().unwrap().to_owned();
    let url = format!("/v1/projects/{project}/reusable-worktrees");

    assert_eq!(
        client.get(&url).await.value()["worktrees"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    let reuse = |chat: ConversationId| json!({ "conversation_id": chat, "project_id": project, "mode": "worktree", "reuse_worktree": id });
    let busy = client
        .post("/v1/conversations", &reuse(ConversationId::new_v7()))
        .await;

    assert_eq!(error_code(&busy), "git_busy");

    client
        .post(&format!("/v1/conversations/{old_chat}/archive"), &json!({}))
        .await;

    let kept = client.get(&url).await.value();

    assert_eq!(kept["worktrees"][0]["worktree_id"], json!(id));

    let taken = client
        .post("/v1/conversations", &reuse(ConversationId::new_v7()))
        .await;

    assert_eq!(taken.status, 201, "{}", taken.body);
    assert_eq!(taken.value()["cwd"], created["cwd"]);
    assert_eq!(
        client.get(&url).await.value()["worktrees"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    let again = client
        .post("/v1/conversations", &reuse(ConversationId::new_v7()))
        .await;

    assert_eq!(again.status, 404, "{}", again.body);
}
