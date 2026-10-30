#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::GroupId;
use serde_json::json;

use support::controls_flow::set_controls;
use support::groups::{Target, body, chat_count, post_group, states};
use support::server::TestServer;
use support::workspace::{home, make_repo, new_chat, open_project};

#[tokio::test]
async fn one_folder_is_refused_unless_every_target_is_in_ask_mode() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let loose = [Target::new("fake").ask(), Target::new("codex")];
    let reply = post_group(
        &client,
        &body(GroupId::new_v7(), Some(project), "in_folder", &loose),
    )
    .await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert!(
        reply
            .body
            .contains("Several agents can't write one folder at once")
    );
    assert_eq!(chat_count(&client).await, 0);
    server.stop();
}

#[tokio::test]
async fn ask_mode_targets_share_the_project_folder_without_a_worktree() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let targets = [Target::new("fake").ask(), Target::new("fake").ask()];
    let reply = post_group(
        &client,
        &body(GroupId::new_v7(), Some(project), "in_folder", &targets),
    )
    .await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(states(&reply), ["started", "started"]);

    let list = client.get("/v1/conversations").await.value();

    for chat in list["conversations"].as_array().unwrap() {
        assert_eq!(chat["worktree_id"], serde_json::Value::Null);
        assert_eq!(chat["permission_mode"], "ask");
    }

    assert!(!repo.join(".markhor-worktrees").exists());
    server.stop();
}

#[tokio::test]
async fn a_projectless_group_in_ask_mode_gets_one_scratch_folder_each() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let targets = [Target::new("fake").ask(), Target::new("fake").ask()];
    let reply = post_group(
        &client,
        &body(GroupId::new_v7(), None, "in_folder", &targets),
    )
    .await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(chat_count(&client).await, 2);
    server.stop();
}

#[tokio::test]
async fn a_worktree_group_never_raises_a_mode_above_the_agents_start() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let mut raising = Target::new("fake");

    raising.mode = Some("full_access");

    let reply = post_group(
        &client,
        &body(
            GroupId::new_v7(),
            Some(project),
            "worktree",
            &[raising, Target::new("fake")],
        ),
    )
    .await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert!(reply.body.contains("never raises"));
    server.stop();
}

#[tokio::test]
async fn an_open_chat_set_to_full_access_joins_a_shared_folder_in_ask_mode() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (open, _) = new_chat(&client, project, "in_folder").await;

    assert_eq!(
        set_controls(&client, open, json!({ "permission_mode": "full_access" })).await,
        200
    );

    let targets = [
        Target::new("fake").ask().adopting(open),
        Target::new("fake").ask(),
    ];
    let reply = post_group(
        &client,
        &body(GroupId::new_v7(), Some(project), "in_folder", &targets),
    )
    .await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    let list = client.get("/v1/conversations").await.value();

    for chat in list["conversations"].as_array().unwrap() {
        assert_eq!(chat["permission_mode"], "ask", "{chat}");
    }

    server.stop();
}
