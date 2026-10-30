#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::folder_files::{FileEdit, FileText, FolderFiles, ReadOnlyReason};
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::client::{Client, HttpReply};
use support::server::TestServer;
use support::workspace::{home, make_repo, new_chat, open_project};

const PNG: [u8; 10] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2];

async fn get(client: &Client, chat: ConversationId, route: &str, query: &str) -> HttpReply {
    client
        .get(&format!("/v1/conversations/{chat}/{route}?{query}"))
        .await
}

/* a chat in a repo whose project lists one reference folder */
async fn with_reference(server: &TestServer) -> (PathBuf, PathBuf, ConversationId, Client) {
    let client = server.client();
    let home = home(server);
    let repo = make_repo(&home.join("site"));
    let cards = home.join("samples/cards");

    std::fs::create_dir_all(cards.join("img")).unwrap();
    std::fs::write(cards.join("card.md"), "# card\n").unwrap();
    std::fs::write(cards.join("img/a.png"), PNG).unwrap();

    let project = open_project(&client, &repo).await;
    let update = json!({ "references": [{ "path": cards.to_str().unwrap() }] });
    let updated = client
        .post(&format!("/v1/projects/{project}/update"), &update)
        .await;

    assert_eq!(updated.status, 200, "{}", updated.body);

    let (chat, _) = new_chat(&client, project, "in_folder").await;

    (repo, cards, chat, client)
}

#[tokio::test]
async fn a_chat_folder_read_names_no_root_and_stays_read_only_while_edits_are_off() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (_, _, chat, client) = with_reference(&server).await;
    let off = client
        .post("/v1/settings/file-edits", &json!({ "enabled": false }))
        .await;

    assert_eq!(off.status, 200, "{}", off.body);

    let read: FileText = get(&client, chat, "file", "path=README.md").await.json();
    let listed: FolderFiles = get(&client, chat, "files", "").await.json();

    assert_eq!(read.root_id, None);
    assert_eq!(listed.root_id, None);
    assert_eq!(
        read.edit,
        FileEdit::ReadOnly {
            reason: ReadOnlyReason::EditsDisabled
        }
    );
}

#[tokio::test]
async fn fresh_true_sees_a_new_file_inside_the_cache_window_and_plain_does_not() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, _, chat, client) = with_reference(&server).await;
    let first: FolderFiles = get(&client, chat, "files", "").await.json();

    std::fs::write(repo.join("later.md"), "x").unwrap();

    let cached: FolderFiles = get(&client, chat, "files", "").await.json();
    let fresh: FolderFiles = get(&client, chat, "files", "fresh=true").await.json();
    let after: FolderFiles = get(&client, chat, "files", "").await.json();

    assert_eq!(first.files, ["README.md"]);
    assert_eq!(cached.files, ["README.md"]);
    assert_eq!(fresh.files, ["README.md", "later.md"]);
    assert_eq!(after.files, ["README.md", "later.md"]);
}

#[tokio::test]
async fn unknown_query_names_are_refused_not_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (_, _, chat, client) = with_reference(&server).await;

    assert_eq!(get(&client, chat, "files", "root=x").await.status, 400);
    assert_eq!(
        get(&client, chat, "image", "path=a.png&root=x")
            .await
            .status,
        400
    );
}
