#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs::File;
use std::time::{Duration, SystemTime};

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::control::reached;
use support::flow::page;
use support::import::{SESSION, fake_session, import, project_at};
use support::server::TestServer;
use support::workspace::{error_code, home};

const OTHER: &str = "0195d1c6-3b3a-7c12-9f00-0000000000bb";

#[tokio::test]
async fn a_crash_between_reading_and_writing_leaves_no_chat_and_the_retry_works() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;
    let chat = ConversationId::new_v7();

    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 4));
    barriers.arm(Point::AfterSessionRead);

    let pending = {
        let client = client.clone();

        tokio::spawn(async move { import(&client, project, "fake", SESSION, chat).await })
    };

    reached(&barriers, Point::AfterSessionRead).await;
    server.crash();
    let _ = pending.await;

    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chats = client.get("/v1/conversations").await.value();

    assert_eq!(chats["conversations"], json!([]), "no half chat");

    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 4));

    assert_eq!(
        import(&client, project, "fake", SESSION, chat).await.status,
        201
    );
    assert_eq!(page(&client, chat).await.blocks.len(), 4);
}

#[tokio::test]
async fn another_folder_or_a_missing_session_is_refused_and_stores_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;

    adapter
        .sessions
        .add(fake_session(&repo.with_file_name("x"), SESSION, 1_000, 4));

    let elsewhere = import(&client, project, "fake", SESSION, ConversationId::new_v7()).await;
    let missing = import(&client, project, "fake", OTHER, ConversationId::new_v7()).await;
    let bad_id = import(&client, project, "fake", "../etc", ConversationId::new_v7()).await;
    let chats = client.get("/v1/conversations").await.value();

    assert_eq!(
        (elsewhere.status, error_code(&elsewhere)),
        (400, "invalid".to_owned())
    );
    assert_eq!(missing.status, 404);
    assert_eq!(bad_id.status, 400);
    assert_eq!(chats["conversations"], json!([]));
}

#[tokio::test]
async fn an_outside_write_after_import_reads_as_an_open_terminal() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;
    let chat = ConversationId::new_v7();
    let file = repo.join(format!("{SESSION}.jsonl"));

    std::fs::write(&file, "{}\n").unwrap();
    set_age(&file, -3_600);
    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 4));
    import(&client, project, "fake", SESSION, chat).await;

    let path = format!("/v1/conversations/{chat}/import");
    let before = client.get(&path).await.value();

    set_age(&file, 10);

    let after = client.get(&path).await.value();

    assert_eq!(before["import"]["terminal_active"], false);
    assert_eq!(after["import"]["terminal_active"], true);
}

#[tokio::test]
async fn an_uppercase_session_id_opens_the_chat_the_lowercase_one_made() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;
    let (first, second) = (ConversationId::new_v7(), ConversationId::new_v7());

    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 4));

    let one = import(&client, project, "fake", SESSION, first).await;
    let two = import(&client, project, "fake", &SESSION.to_uppercase(), second).await;
    let chats = client.get("/v1/conversations").await.value();

    assert_eq!(one.status, 201);
    assert_eq!(
        (two.status, two.value()["conversation_id"].clone()),
        (200, json!(first)),
        "{}",
        two.body
    );
    assert_eq!(chats["conversations"].as_array().unwrap().len(), 1);
}

/* seconds from now; negative is the past */
fn set_age(path: &std::path::Path, seconds: i64) {
    let now = SystemTime::now();
    let at = match u64::try_from(seconds) {
        Ok(ahead) => now + Duration::from_secs(ahead),
        Err(_) => now - Duration::from_secs(seconds.unsigned_abs()),
    };

    File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(at)
        .unwrap();
}
