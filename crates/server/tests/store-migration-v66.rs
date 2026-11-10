#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;
use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use serde_json::{Value, json};

use support::binary::{markhor_cli, text};
use support::client::Client;
use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::server::TestServer;

fn options_column(conn: &Connection) -> Vec<(String, String, Option<String>)> {
    let mut statement = conn
        .prepare(
            "SELECT name, type, dflt_value FROM pragma_table_info('conversations')
             WHERE name = 'agent_options'",
        )
        .unwrap();

    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn stored_options(dir: &Path) -> Option<String> {
    database(dir)
        .query_row("SELECT agent_options FROM conversations", [], |row| {
            row.get(0)
        })
        .unwrap()
}

async fn set_options(client: &Client, chat: ConversationId, body: Value) -> Value {
    let path = format!("/v1/conversations/{chat}/agent-options");
    let reply = client.post(&path, &body).await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.value()
}

#[tokio::test]
async fn an_older_database_migrates_with_default_options_and_keeps_a_set_one() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let chat = create_conversation(&server.client()).await;

    server.stop();
    support::schema_undo_steps::undo_to(&database(dir.path()), 65);
    assert!(options_column(&database(dir.path())).is_empty());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(stored_options(dir.path()), None);

    let reply = set_options(&client, chat, json!({ "fast_mode": true })).await;

    assert_eq!(reply["agent_options"], json!({ "fast_mode": true }));
    assert_eq!(
        client
            .post(
                &format!("/v1/conversations/{chat}/agent-options"),
                &json!({})
            )
            .await
            .status,
        400
    );

    adapter.push_script(Script::new().session().completed());

    let command = send_new(&client, chat, "go fast").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;
    assert_eq!(
        adapter.starts().last().unwrap().controls.options.fast_mode,
        Some(true)
    );
    server.stop();

    let before = stored_options(dir.path());
    let args: [&OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];
    let output = markhor_cli(&args).await;

    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(before.as_deref(), Some(r#"{"fast_mode":true}"#));
    assert_eq!(stored_options(dir.path()), before);
}

#[tokio::test]
async fn a_migrated_database_has_the_same_column_as_a_new_one() {
    let fresh = tempfile::tempdir().unwrap();
    let old = tempfile::tempdir().unwrap();

    TestServer::start(fresh.path(), FakeAdapter::new(Barriers::new())).stop();
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();
    support::schema_undo_steps::undo_to(&database(old.path()), 65);
    TestServer::start(old.path(), FakeAdapter::new(Barriers::new())).stop();

    assert_eq!(
        options_column(&database(old.path())),
        options_column(&database(fresh.path()))
    );
    assert_eq!(
        options_column(&database(fresh.path())),
        [("agent_options".to_owned(), "TEXT".to_owned(), None)]
    );
}
