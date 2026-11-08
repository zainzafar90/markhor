#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::folder_files::{FileSource, FileText, FolderFiles};
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::client::{Client, HttpReply};
use support::server::TestServer;
use support::workspace::{error_code, home, make_repo, new_chat, open_project};

async fn files(client: &Client, chat: ConversationId) -> FolderFiles {
    let reply = client.get(&format!("/v1/conversations/{chat}/files")).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

async fn file(client: &Client, chat: ConversationId, path: &str) -> HttpReply {
    let query = format!("path={}", path.replace('/', "%2F"));

    client
        .get(&format!("/v1/conversations/{chat}/file?{query}"))
        .await
}

#[tokio::test]
async fn a_repo_lists_tracked_and_untracked_files_but_not_ignored_ones() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    std::fs::write(repo.join(".gitignore"), "*.log\n").unwrap();
    std::fs::write(repo.join("debug.log"), "noise").unwrap();
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(repo.join("src/new.rs"), "fn main() {}\n").unwrap();

    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;
    let listed = files(&client, chat).await;

    assert_eq!(listed.source, FileSource::Git);
    assert_eq!(listed.files, [".gitignore", "README.md", "src/new.rs"]);
    assert!(!listed.truncated);

    let read: FileText = file(&client, chat, "src/new.rs").await.json();

    assert_eq!((read.text.as_str(), read.size), ("fn main() {}\n", 13));
}

#[tokio::test]
async fn a_plain_folder_is_walked_and_reads_stay_inside_it() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = ConversationId::new_v7();
    let created = client
        .post("/v1/conversations", &json!({ "conversation_id": chat }))
        .await
        .value();
    let cwd = PathBuf::from(created["cwd"].as_str().unwrap());

    std::fs::write(cwd.join("notes.md"), "# notes\n").unwrap();
    std::fs::create_dir_all(cwd.join("node_modules/x")).unwrap();
    std::fs::write(cwd.join("node_modules/x/index.js"), "x").unwrap();

    let listed = files(&client, chat).await;

    assert_eq!(listed.source, FileSource::Walk);
    assert_eq!(listed.files, ["notes.md"]);

    let escape = file(&client, chat, "../../markhor.sqlite3").await;
    let missing = file(&client, chat, "nope.md").await;

    assert_eq!(
        (escape.status, error_code(&escape).as_str()),
        (400, "invalid")
    );
    assert_eq!(
        (missing.status, error_code(&missing).as_str()),
        (404, "path_not_found")
    );
}

#[tokio::test]
async fn symlinks_are_named_in_a_repo_and_in_a_plain_folder() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));

    std::os::unix::fs::symlink("/etc/hosts", repo.join("escape")).unwrap();

    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;
    let listed = files(&client, chat).await;

    assert_eq!(listed.source, FileSource::Git);
    assert!(listed.files.contains(&"escape".to_owned()));
    assert_eq!(listed.links, ["escape"]);

    let plain = ConversationId::new_v7();
    let created = client
        .post("/v1/conversations", &json!({ "conversation_id": plain }))
        .await
        .value();
    let cwd = PathBuf::from(created["cwd"].as_str().unwrap());

    std::fs::write(cwd.join("a.md"), "x").unwrap();
    std::os::unix::fs::symlink("a.md", cwd.join("b.md")).unwrap();

    let walked = files(&client, plain).await;

    assert_eq!(walked.files, ["a.md", "b.md"]);
    assert_eq!(walked.links, ["b.md"]);
}
