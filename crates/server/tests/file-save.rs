#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;
use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::event::Event;
use markhor_contract::file_write::FileWriteReply;
use markhor_contract::folder_files::{FileEdit, FileText, LineEnding, ReadOnlyReason};
use markhor_contract::ids::ConversationId;
use serde_json::json;
use sha2::{Digest, Sha256};

use support::client::Client;
use support::server::TestServer;
use support::sse::SseStream;
use support::workspace::{error_code, home, make_repo, new_chat, open_project};

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

async fn rig(server: &TestServer) -> (PathBuf, ConversationId, Client) {
    let client = server.client();
    let repo = make_repo(&home(server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, _) = new_chat(&client, project, "in_folder").await;

    (repo, chat, client)
}

async fn save(
    client: &Client,
    chat: ConversationId,
    path: &str,
    text: &str,
    expected: &str,
    overwrite: bool,
) -> support::client::HttpReply {
    let body = json!({
        "path": path,
        "text": text,
        "expected_hash": expected,
        "overwrite_confirmed": overwrite,
    });

    client
        .post(&format!("/v1/conversations/{chat}/file"), &body)
        .await
}

async fn read(client: &Client, chat: ConversationId, path: &str) -> FileText {
    client
        .get(&format!("/v1/conversations/{chat}/file?path={path}"))
        .await
        .json()
}

#[tokio::test]
async fn a_file_in_the_chat_folder_reads_editable_with_its_exact_facts() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = rig(&server).await;
    let disk = b"\xEF\xBB\xBFone\r\ntwo\r\n";

    std::fs::write(repo.join("win.txt"), disk).unwrap();

    let file = read(&client, chat, "win.txt").await;
    let exact = file.exact.unwrap();

    assert_eq!(file.edit, FileEdit::Editable);
    assert_eq!(file.text, "one\ntwo\n");
    assert_eq!(exact.hash, hash(disk));
    assert_eq!((exact.bom, exact.line_ending), (true, LineEnding::Crlf));
}

#[tokio::test]
async fn a_save_writes_the_file_returns_the_new_hash_and_announces_file_saved() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = rig(&server).await;
    let mut events = SseStream::open(&client, "/v1/events?after=0", None).await;
    let opened = read(&client, chat, "README.md").await.exact.unwrap().hash;
    let reply = save(&client, chat, "README.md", "changed\n", &opened, false).await;
    let saved: FileWriteReply = reply.json();

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(std::fs::read(repo.join("README.md")).unwrap(), b"changed\n");
    assert_eq!(saved.hash, hash(b"changed\n"));

    let announced = loop {
        let frame = events.next(Duration::from_secs(5)).await.unwrap();

        if let Ok(envelope) =
            serde_json::from_str::<markhor_contract::event::EventEnvelope>(&frame.data)
            && let Event::FileSaved(event) = envelope.event
        {
            break event;
        }
    };

    assert_eq!(
        (announced.path.as_str(), announced.hash),
        ("README.md", saved.hash)
    );
}

#[tokio::test]
async fn a_save_after_the_file_changed_is_a_409_conflict_until_overwrite_is_confirmed() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = rig(&server).await;
    let opened = read(&client, chat, "README.md").await.exact.unwrap().hash;

    std::fs::write(repo.join("README.md"), "agent was here\n").unwrap();

    let refused = save(&client, chat, "README.md", "mine\n", &opened, false).await;

    assert_eq!(
        (refused.status, error_code(&refused).as_str()),
        (409, "file_conflict")
    );
    assert_eq!(
        std::fs::read(repo.join("README.md")).unwrap(),
        b"agent was here\n"
    );

    let forced = save(&client, chat, "README.md", "mine\n", &opened, true).await;

    assert_eq!(forced.status, 200, "{}", forced.body);
    assert_eq!(std::fs::read(repo.join("README.md")).unwrap(), b"mine\n");
}

#[tokio::test]
async fn git_internals_are_never_written_and_read_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = rig(&server).await;
    let config = std::fs::read(repo.join(".git/config")).unwrap();
    let refused = save(&client, chat, ".git/config", "x", &hash(&config), true).await;
    let shown = read(&client, chat, ".git/config").await;

    assert_eq!(
        (refused.status, error_code(&refused).as_str()),
        (422, "unsupported")
    );
    assert_eq!(std::fs::read(repo.join(".git/config")).unwrap(), config);
    assert_eq!(
        shown.edit,
        FileEdit::ReadOnly {
            reason: ReadOnlyReason::GitFolder
        }
    );
}

#[tokio::test]
async fn turning_file_edits_off_refuses_saves_and_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let (repo, chat, client) = rig(&server).await;
    let opened = read(&client, chat, "README.md").await.exact.unwrap().hash;
    let off = client
        .post("/v1/settings/file-edits", &json!({ "enabled": false }))
        .await;

    assert_eq!(off.status, 200, "{}", off.body);

    let refused = save(&client, chat, "README.md", "x\n", &opened, false).await;

    assert_eq!(
        (refused.status, error_code(&refused).as_str()),
        (422, "unsupported")
    );
    assert_ne!(std::fs::read(repo.join("README.md")).unwrap(), b"x\n");

    server.stop();

    let again = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let state = again.client().get("/v1/settings/file-edits").await.value();

    assert_eq!(state["enabled"], false);
}
