#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use markhor_server::SCHEMA_VERSION;

use support::flow::{create_conversation, send_new, wait_status};
use support::import::{SESSION, fake_session, import, project_at};
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;
use support::workspace::home;

#[tokio::test]
async fn a_v20_server_gains_session_import_and_to_do_lists_and_keeps_its_chats() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "before the upgrade").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;
    server.stop();
    undo_to(&database(dir.path()), 20);

    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;

    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 2));

    let imported = import(&client, project, "fake", SESSION, ConversationId::new_v7()).await;
    let todos = client.get(&format!("/v1/conversations/{chat}/todos")).await;
    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(imported.status, 201, "{}", imported.body);
    assert_eq!(todos.value()["items"], serde_json::json!([]));
}
