#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::file_write::{FileRenameReply, FileWriteReply};
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::client::{Client, HttpReply};
use support::server::TestServer;
use support::workspace::{error_code, home, make_repo, new_chat, open_project};

async fn rig(server: &TestServer) -> (PathBuf, ConversationId, Client) {
    let client = server.client();
    let repo = make_repo(&home(server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;

    (repo, chat, client)
}

async fn create(client: &Client, chat: ConversationId, path: &str) -> HttpReply {
    client
        .post(
            &format!("/v1/conversations/{chat}/file/create"),
            &json!({ "path": path }),
        )
        .await
}

async fn rename(client: &Client, chat: ConversationId, from: &str, to: &str) -> HttpReply {
    client
        .post(
            &format!("/v1/conversations/{chat}/file/rename"),
            &json!({ "from": from, "to": to }),
        )
        .await
}

fn refused(reply: &HttpReply) -> (u16, String) {
    (reply.status, error_code(reply))
}

#[tokio::test]
async fn a_new_file_is_created_empty_and_never_replaces_one() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = rig(&server).await;
    let made = create(&client, chat, "notes.md").await;
    let reply: FileWriteReply = made.json();

    assert_eq!(made.status, 200, "{}", made.body);
    assert_eq!((reply.path.as_str(), reply.size), ("notes.md", 0));
    assert_eq!(std::fs::read(repo.join("notes.md")).unwrap(), b"");

    std::fs::write(repo.join("notes.md"), "mine").unwrap();

    assert_eq!(
        refused(&create(&client, chat, "notes.md").await),
        (409, "path_exists".to_owned())
    );
    assert_eq!(
        refused(&create(&client, chat, "README.md").await),
        (409, "path_exists".to_owned())
    );
    assert_eq!(std::fs::read(repo.join("notes.md")).unwrap(), b"mine");
    server.stop();
}

#[tokio::test]
async fn a_rename_moves_the_file_and_never_replaces_one() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = rig(&server).await;

    std::fs::write(repo.join("a.txt"), "one").unwrap();
    std::fs::write(repo.join("b.txt"), "two").unwrap();

    let blocked = rename(&client, chat, "a.txt", "b.txt").await;

    assert_eq!(refused(&blocked), (409, "path_exists".to_owned()));
    assert_eq!(std::fs::read(repo.join("b.txt")).unwrap(), b"two");

    let moved = rename(&client, chat, "a.txt", "c.txt").await;
    let reply: FileRenameReply = moved.json();

    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!((reply.from.as_str(), reply.to.as_str()), ("a.txt", "c.txt"));
    assert_eq!(std::fs::read(repo.join("c.txt")).unwrap(), b"one");
    assert!(!repo.join("a.txt").exists());

    let missing = rename(&client, chat, "a.txt", "d.txt").await;

    assert_eq!(refused(&missing), (404, "path_not_found".to_owned()));
    server.stop();
}

#[tokio::test]
async fn neither_route_leaves_the_folder_through_a_link_or_into_git() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = rig(&server).await;
    let outside = tempfile::tempdir().unwrap();

    std::os::unix::fs::symlink(outside.path(), repo.join("away")).unwrap();

    assert_eq!(
        refused(&create(&client, chat, "away/a.txt").await),
        (403, "path_outside_home".to_owned())
    );
    assert_eq!(
        refused(&rename(&client, chat, "README.md", "away/a.txt").await),
        (403, "path_outside_home".to_owned())
    );
    assert_eq!(
        refused(&create(&client, chat, ".git/hook").await),
        (422, "unsupported".to_owned())
    );
    assert_eq!(
        refused(&rename(&client, chat, "README.md", ".git/x").await),
        (422, "unsupported".to_owned())
    );
    assert!(std::fs::read_dir(outside.path()).unwrap().next().is_none());
    assert!(repo.join("README.md").exists());
    server.stop();
}

#[tokio::test]
async fn turning_file_edits_off_refuses_create_and_rename() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = rig(&server).await;
    let off = client
        .post("/v1/settings/file-edits", &json!({ "enabled": false }))
        .await;

    assert_eq!(off.status, 200, "{}", off.body);
    assert_eq!(
        refused(&create(&client, chat, "x.txt").await),
        (422, "unsupported".to_owned())
    );
    assert_eq!(
        refused(&rename(&client, chat, "README.md", "x.txt").await),
        (422, "unsupported".to_owned())
    );
    assert!(!repo.join("x.txt").exists() && repo.join("README.md").exists());
    server.stop();
}
