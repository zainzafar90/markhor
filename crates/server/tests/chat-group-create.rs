#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::GroupId;
use serde_json::json;

use support::flow::wait_status;
use support::groups::{Target, body, chat_count, groups, post_group, states};
use support::server::TestServer;
use support::workspace::{git, home, make_repo, open_project, worktree_chat};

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
        folders.push(
            repo.join(".markhor-worktrees")
                .join(target.chat.to_string()),
        );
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

    let mut named = branches.clone();

    named.sort();
    assert_eq!(
        named,
        [
            "markhor/fix-the-flaky-login-test",
            "markhor/fix-the-flaky-login-test-2",
            "markhor/fix-the-flaky-login-test-3",
        ]
    );

    let labels: Vec<String> = reply.value()["group"]["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|member| member["label"].as_str().unwrap().to_owned())
        .collect();

    assert_eq!(labels, ["Fake agent #1", "Fake agent #2", "Fake agent #3"]);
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
