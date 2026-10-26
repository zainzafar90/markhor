#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::block::BlockKind;
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::GroupId;

use support::flow::wait_status;
use support::groups::{Target, body, chat_count, groups, post_group, states};
use support::server::TestServer;
use support::workspace::{error_code, git, home, make_repo, open_project, worktree_chat};

#[tokio::test]
async fn three_targets_make_three_chats_in_three_worktrees_with_the_same_first_prompt() {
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
    let reply = post_group(&client, &request).await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(states(&reply), ["started", "started", "started"]);

    let mut folders = Vec::new();

    for target in &targets {
        wait_status(
            &client,
            target.chat,
            target.command,
            CommandStatus::Completed,
        )
        .await;

        let page = support::flow::page(&client, target.chat).await;
        let first = serde_json::to_string(&page.blocks).unwrap();

        assert!(first.contains("Fix the flaky login test"), "{first}");
        folders.push(repo.join(".zenro-worktrees").join(target.chat.to_string()));
    }

    for folder in &folders {
        assert!(folder.join("README.md").exists(), "{folder:?}");
    }

    let branches: Vec<String> = folders
        .iter()
        .map(|folder| git(folder, &["branch", "--show-current"]))
        .collect();

    assert_eq!(
        branches
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        3,
        "{branches:?}"
    );
    assert_eq!(chat_count(&client).await, 3);

    let labels: Vec<String> = reply.value()["group"]["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|member| member["label"].as_str().unwrap().to_owned())
        .collect();

    assert_eq!(labels, ["Fake #1", "Fake #2", "Fake #3"]);
    server.stop();
}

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
        .join(".zenro-worktrees")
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

#[tokio::test]
async fn the_open_empty_chat_is_the_first_target_so_no_stray_chat_is_left() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (open, _) = worktree_chat(&client, project).await;
    let targets = [
        Target::new("fake").adopting(open),
        Target::new("fake"),
        Target::new("fake"),
    ];
    let request = body(GroupId::new_v7(), Some(project), "worktree", &targets);
    let reply = post_group(&client, &request).await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(chat_count(&client).await, 3);
    assert_eq!(
        reply.value()["group"]["members"][0]["conversation_id"],
        json!(open)
    );
    server.stop();
}

#[tokio::test]
async fn a_chat_that_already_has_a_message_cannot_join_a_group() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (used, _) = worktree_chat(&client, project).await;

    support::flow::send_new(&client, used, "earlier").await;

    let targets = [Target::new("fake").adopting(used), Target::new("fake")];
    let reply = post_group(
        &client,
        &body(GroupId::new_v7(), Some(project), "worktree", &targets),
    )
    .await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert_eq!(chat_count(&client).await, 1, "nothing else was stored");
    assert!(
        groups(&client).await["groups"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    server.stop();
}

#[tokio::test]
async fn five_targets_are_refused_and_nothing_is_stored() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let targets: Vec<Target> = (0..5).map(|_| Target::new("fake")).collect();
    let reply = post_group(
        &client,
        &body(GroupId::new_v7(), Some(project), "worktree", &targets),
    )
    .await;

    assert_eq!(reply.status, 400);
    assert_eq!(chat_count(&client).await, 0);
    server.stop();
}
