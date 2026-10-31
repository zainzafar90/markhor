#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::GroupId;
use serde_json::json;

use support::attachment::{PNG, upload};
use support::flow::{page, wait_status};
use support::groups::{Target, body, post_group};
use support::server::TestServer;
use support::workspace::{home, make_repo, open_project, worktree_chat};

fn stored_files(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| {
            if path.is_dir() {
                stored_files(&path)
            } else {
                1
            }
        })
        .sum()
}

#[tokio::test]
async fn an_image_is_stored_once_and_shows_in_every_chat_of_the_group() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (open, _) = worktree_chat(&client, project).await;
    let image = upload(&client, open, "shot.png", "image", "image/png", PNG).await;
    let targets = [
        Target::new("fake").adopting(open),
        Target::new("fake"),
        Target::new("fake"),
    ];
    let mut request = body(GroupId::new_v7(), Some(project), "worktree", &targets);

    request["attachments"] = json!([image]);

    let reply = post_group(&client, &request).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    for target in &targets {
        wait_status(
            &client,
            target.chat,
            target.command,
            CommandStatus::Completed,
        )
        .await;

        let blocks = page(&client, target.chat).await.blocks;
        let shown: Vec<_> = blocks
            .iter()
            .filter_map(|block| match &block.kind {
                BlockKind::UserText { attachments, .. } => Some(attachments.clone()),
                _ => None,
            })
            .collect();

        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].len(), 1, "{:?}", target.chat);
        assert_eq!(shown[0][0].attachment_id, image);
    }

    assert_eq!(stored_files(&server.data_dir.join("attachments")), 1);

    let again = post_group(&client, &request).await;

    assert_eq!(again.status, 200, "{}", again.body);
    server.stop();
}

#[tokio::test]
async fn a_file_from_some_other_chat_cannot_be_shared_into_a_group() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (open, _) = worktree_chat(&client, project).await;
    let (other, _) = worktree_chat(&client, project).await;
    let image = upload(&client, other, "shot.png", "image", "image/png", PNG).await;
    let targets = [Target::new("fake").adopting(open), Target::new("fake")];
    let mut request = body(GroupId::new_v7(), Some(project), "worktree", &targets);

    request["attachments"] = json!([image]);

    let reply = post_group(&client, &request).await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert!(
        support::groups::groups(&client).await["groups"]
            .as_array()
            .unwrap()
            .is_empty(),
        "a refused send stores no group"
    );
    server.stop();
}
