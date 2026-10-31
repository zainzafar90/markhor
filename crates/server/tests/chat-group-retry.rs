#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::GroupId;
use serde_json::json;

use support::flow::wait_status;
use support::groups::{Target, body, chat_count, post_group, states};
use support::server::TestServer;
use support::workspace::{error_code, home, make_repo, open_project};

#[tokio::test]
async fn a_retry_with_the_same_ids_gives_three_chats_not_six() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let targets = [
        Target::new("fake"),
        Target::new("fake"),
        Target::new("fake"),
    ];
    let request = body(GroupId::new_v7(), Some(project), "worktree", &targets);

    assert_eq!(post_group(&client, &request).await.status, 201);

    let again = post_group(&client, &request).await;

    assert_eq!(again.status, 200, "{}", again.body);
    assert_eq!(again.value()["replayed"], json!(true));
    assert_eq!(chat_count(&client).await, 3);

    for target in &targets {
        wait_status(
            &client,
            target.chat,
            target.command,
            CommandStatus::Completed,
        )
        .await;

        let page = support::flow::page(&client, target.chat).await;
        let prompts = page
            .blocks
            .iter()
            .filter(|block| matches!(block.kind, BlockKind::UserText { .. }))
            .count();

        assert_eq!(prompts, 1, "one first prompt per chat");
    }

    server.stop();
}

#[tokio::test]
async fn a_changed_request_under_the_same_group_id_is_a_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let group = GroupId::new_v7();
    let targets = [Target::new("fake"), Target::new("fake")];
    let mut request = body(group, Some(project), "worktree", &targets);

    assert_eq!(post_group(&client, &request).await.status, 201);

    request["text"] = json!("something else");

    let conflict = post_group(&client, &request).await;

    assert_eq!(conflict.status, 409);
    assert_eq!(error_code(&conflict), "group_id_conflict");
    server.stop();
}

#[tokio::test]
async fn an_agent_this_server_lacks_fails_alone_and_the_others_still_run() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let targets = [
        Target::new("fake"),
        Target::new("codex"),
        Target::new("fake"),
    ];
    let request = body(GroupId::new_v7(), Some(project), "worktree", &targets);
    let reply = post_group(&client, &request).await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(states(&reply), ["started", "failed", "started"]);
    assert!(
        reply.value()["group"]["members"][1]["failure"]
            .as_str()
            .unwrap()
            .contains("not enabled")
    );
    assert_eq!(chat_count(&client).await, 2);

    wait_status(
        &client,
        targets[0].chat,
        targets[0].command,
        CommandStatus::Completed,
    )
    .await;

    let again = post_group(&client, &request).await;

    assert_eq!(states(&again), ["started", "failed", "started"]);
    assert_eq!(chat_count(&client).await, 2, "a retry never doubles");
    server.stop();
}

#[tokio::test]
async fn a_worktree_that_cannot_be_made_fails_that_target_and_a_retry_starts_it() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let targets = [Target::new("fake"), Target::new("fake")];
    let blocker = repo
        .join(".markhor-worktrees")
        .join(targets[1].chat.to_string());

    std::fs::create_dir_all(&blocker).unwrap();

    let request = body(GroupId::new_v7(), Some(project), "worktree", &targets);
    let reply = post_group(&client, &request).await;

    assert_eq!(states(&reply), ["started", "failed"], "{}", reply.body);

    std::fs::remove_dir_all(&blocker).unwrap();

    let again = post_group(&client, &request).await;

    assert_eq!(states(&again), ["started", "started"], "{}", again.body);
    assert_eq!(chat_count(&client).await, 2);
    wait_status(
        &client,
        targets[1].chat,
        targets[1].command,
        CommandStatus::Completed,
    )
    .await;
    server.stop();
}
