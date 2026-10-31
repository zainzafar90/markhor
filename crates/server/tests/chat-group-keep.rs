#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{ConversationId, GroupId};
use serde_json::{Value, json};

use support::flow::wait_status;
use support::groups::{Target, body, groups, post_group};
use support::server::TestServer;
use support::workspace::{error_code, home, make_repo, open_project, worktrees};

struct Made {
    server: TestServer,
    repo: std::path::PathBuf,
    project: markhor_contract::ids::ProjectId,
    group: GroupId,
    chats: Vec<ConversationId>,
}

async fn made(dir: &std::path::Path, count: usize) -> Made {
    let server = TestServer::start(dir, FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let targets: Vec<Target> = (0..count).map(|_| Target::new("fake")).collect();
    let group = GroupId::new_v7();
    let reply = post_group(&client, &body(group, Some(project), "worktree", &targets)).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    for target in &targets {
        wait_status(
            &client,
            target.chat,
            target.command,
            CommandStatus::Completed,
        )
        .await;
    }

    Made {
        server,
        repo,
        project,
        group,
        chats: targets.iter().map(|target| target.chat).collect(),
    }
}

async fn keep(made: &Made, chat: ConversationId) -> support::client::HttpReply {
    made.server
        .client()
        .post(
            &format!("/v1/chat-groups/{}/keep", made.group),
            &json!({ "conversation_id": chat }),
        )
        .await
}

async fn archived(made: &Made) -> Vec<String> {
    let reply = made
        .server
        .client()
        .get("/v1/conversations?archived=true")
        .await;

    reply.value()["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|chat| chat["conversation_id"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn keeping_one_archives_the_rest_and_leaves_every_worktree_folder_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let made = made(dir.path(), 3).await;
    let reply = keep(&made, made.chats[1]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["archived"].as_array().unwrap().len(), 2);

    let gone = archived(&made).await;

    assert!(gone.contains(&made.chats[0].to_string()));
    assert!(gone.contains(&made.chats[2].to_string()));
    assert!(!gone.contains(&made.chats[1].to_string()));

    for chat in &made.chats {
        let folder = made.repo.join(".markhor-worktrees").join(chat.to_string());

        assert!(folder.exists(), "never force-removed: {folder:?}");
    }

    let list = worktrees(&made.server.client(), made.project).await;
    let states: Vec<&str> = list["worktrees"]
        .as_array()
        .unwrap()
        .iter()
        .map(|worktree| worktree["state"].as_str().unwrap())
        .collect();

    assert_eq!(
        states.iter().filter(|state| **state == "abandoned").count(),
        2
    );
    assert!(
        groups(&made.server.client()).await["groups"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    made.server.stop();
}

#[tokio::test]
async fn keeping_the_same_chat_again_replays_and_a_different_one_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let made = made(dir.path(), 2).await;

    assert_eq!(keep(&made, made.chats[0]).await.status, 200);

    let again = keep(&made, made.chats[0]).await;

    assert_eq!(again.value()["replayed"], Value::Bool(true));

    let other = keep(&made, made.chats[1]).await;

    assert_eq!(other.status, 400, "{}", other.body);
    made.server.stop();
}

#[tokio::test]
async fn a_chat_outside_the_group_cannot_be_kept() {
    let dir = tempfile::tempdir().unwrap();
    let made = made(dir.path(), 2).await;
    let stranger = keep(&made, ConversationId::new_v7()).await;

    assert_eq!(error_code(&stranger), "invalid");
    assert!(archived(&made).await.is_empty());
    made.server.stop();
}

#[tokio::test]
async fn an_archived_member_shrinks_the_group_and_one_left_is_a_plain_chat() {
    let dir = tempfile::tempdir().unwrap();
    let made = made(dir.path(), 3).await;
    let client = made.server.client();
    let archive = |chat: ConversationId| format!("/v1/conversations/{chat}/archive");

    assert_eq!(
        client
            .post(&archive(made.chats[0]), &json!({}))
            .await
            .status,
        200
    );

    let list = groups(&client).await;

    assert_eq!(list["groups"][0]["members"].as_array().unwrap().len(), 2);
    assert_eq!(
        client
            .post(&archive(made.chats[1]), &json!({}))
            .await
            .status,
        200
    );
    assert!(
        groups(&client).await["groups"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    made.server.stop();
}
