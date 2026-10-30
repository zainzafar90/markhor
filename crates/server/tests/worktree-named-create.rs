#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::server::TestServer;
use support::workspace::{error_code, git, home, make_repo, open_project};

#[tokio::test]
async fn typed_branch_is_created_before_the_chat_and_replays_without_renaming() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let request = json!({
        "conversation_id": ConversationId::new_v7(),
        "project_id": project,
        "mode": "worktree",
        "branch": "fix/login",
    });
    let reply = client.post("/v1/conversations", &request).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    let created = reply.value();
    let folder = Path::new(created["cwd"].as_str().unwrap());

    assert_eq!(git(folder, &["branch", "--show-current"]), "fix/login");

    let renamed = client
        .post(
            &format!(
                "/v1/worktrees/{}/rename-branch",
                created["worktree_id"].as_str().unwrap()
            ),
            &json!({"branch": "fix/later"}),
        )
        .await;

    assert_eq!(renamed.status, 200, "{}", renamed.body);

    let replay = client.post("/v1/conversations", &request).await;

    assert_eq!(replay.status, 200, "{}", replay.body);
    assert_eq!(replay.value()["replayed"], true);
    assert_eq!(git(folder, &["branch", "--show-current"]), "fix/later");

    let mut conflicting = request;

    conflicting["branch"] = json!("fix/different");

    assert_eq!(
        error_code(&client.post("/v1/conversations", &conflicting).await),
        "conversation_id_conflict"
    );
}

#[tokio::test]
async fn an_existing_typed_branch_is_refused_without_a_suffix() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let chat = ConversationId::new_v7();
    let refused = client
        .post(
            "/v1/conversations",
            &json!({
                "conversation_id": chat,
                "project_id": project,
                "mode": "worktree",
                "branch": "main",
            }),
        )
        .await;

    assert_eq!(error_code(&refused), "invalid");
    assert!(
        !repo
            .join(".markhor-worktrees")
            .join(chat.to_string())
            .exists()
    );
    assert!(git(&repo, &["branch", "--list", "main-2"]).is_empty());
}
