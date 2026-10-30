#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::timeline::TimelineTurns;
use markhor_server::SCHEMA_VERSION;
use serde_json::json;

use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::schema_undo_bookmarks::undo_v25;
use support::schema_undo_checkpoints::undo_v27;
use support::server::TestServer;

#[tokio::test]
async fn a_v24_server_gains_bookmarks_and_keeps_its_chats() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "before the upgrade").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;
    server.stop();
    undo_v27(&database(dir.path()));
    undo_v25(&database(dir.path()));

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let body = json!({ "block_id": format!("cmd:{command}"), "bookmarked": true });
    let marked = client
        .post(&format!("/v1/conversations/{chat}/bookmarks"), &body)
        .await;
    let turns: TimelineTurns = client
        .get(&format!("/v1/conversations/{chat}/turns?slots=5"))
        .await
        .json();
    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(marked.status, 200);
    assert!(turns.groups[0].bookmarked);

    server.stop();
}
