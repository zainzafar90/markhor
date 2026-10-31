#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::server::TestServer;
use support::workspace::{git, home, make_repo, open_project};

fn chat(project: impl serde::Serialize, mode: Option<&str>) -> Value {
    json!({ "conversation_id": ConversationId::new_v7(), "project_id": project, "mode": mode })
}

#[tokio::test]
async fn a_project_default_places_chats_that_name_no_mode() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let path = format!("/v1/projects/{project}/new-chats");

    git(&repo, &["branch", "develop"]);

    let unset = client.get(&path).await;

    assert_eq!(unset.value()["start_in"], "in_folder");
    assert_eq!(unset.value()["base"], Value::Null);

    let plain = client.post("/v1/conversations", &chat(project, None)).await;

    assert_eq!(plain.value()["worktree_id"], Value::Null);

    let set = json!({ "start_in": "worktree", "base": "develop" });
    let saved = client.post(&path, &set).await;

    assert_eq!(saved.status, 200, "{}", saved.body);
    assert_eq!(client.get(&path).await.value()["base"], "develop");

    let placed = client.post("/v1/conversations", &chat(project, None)).await;

    assert_eq!(placed.status, 201, "{}", placed.body);
    assert!(placed.value()["worktree_id"].is_string());

    let folder = client
        .post("/v1/conversations", &chat(project, Some("in_folder")))
        .await;

    assert_eq!(folder.value()["cwd"], repo.to_str().unwrap());
}

/* the phone and web retry with the mode they first sent: none */
#[tokio::test]
async fn a_retry_with_no_mode_replays_a_defaulted_worktree_chat() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let path = format!("/v1/projects/{project}/new-chats");
    let set = json!({ "start_in": "worktree", "base": null });

    assert_eq!(client.post(&path, &set).await.status, 200);

    let body = chat(project, None);
    let first = client.post("/v1/conversations", &body).await;
    let again = client.post("/v1/conversations", &body).await;

    assert_eq!(first.status, 201, "{}", first.body);
    assert_eq!(again.status, 200, "{}", again.body);
    assert_eq!(again.value()["replayed"], true);
    assert_eq!(again.value()["worktree_id"], first.value()["worktree_id"]);

    let in_folder = json!({
        "conversation_id": body["conversation_id"],
        "project_id": project,
        "mode": "in_folder",
    });

    assert_eq!(
        client.post("/v1/conversations", &in_folder).await.status,
        409
    );
}

#[tokio::test]
async fn a_base_that_could_be_a_flag_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let path = format!("/v1/projects/{project}/new-chats");
    let bad = json!({ "start_in": "worktree", "base": "--upload-pack=x" });

    assert_eq!(client.post(&path, &bad).await.status, 400);
}
