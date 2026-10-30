#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::fs::symlink;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;

use support::flow::{send_new, wait_status};
use support::git_actions::repo_with_remote;
use support::recovery::database;
use support::server::TestServer;
use support::workspace::{new_chat, open_project};

#[tokio::test]
async fn one_chat_with_an_unreadable_folder_never_starves_another_chats_command() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (repo, _bare) = repo_with_remote(&server, "origin");
    let project = open_project(&client, &repo).await;
    let (broken, _) = new_chat(&client, project, "in_folder").await;
    let (healthy, _) = new_chat(&client, project, "in_folder").await;
    let loop_link = dir.path().join("loop");

    symlink(&loop_link, &loop_link).unwrap();
    database(dir.path())
        .execute(
            "UPDATE conversations SET cwd = ?1 WHERE conversation_id = ?2",
            [
                loop_link.join("work").to_string_lossy().into_owned(),
                broken.to_string(),
            ],
        )
        .unwrap();

    let stuck = send_new(&client, broken, "never starts").await;
    let fine = send_new(&client, healthy, "runs").await;

    wait_status(&client, healthy, fine, CommandStatus::Completed).await;
    wait_status(&client, broken, stuck, CommandStatus::Failed).await;
}
