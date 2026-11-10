#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::ConversationList;
use markhor_server::SCHEMA_VERSION;

use support::flow::{create_conversation, set_subagents};
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

const INDEXED: &str = "SELECT (SELECT schema_version FROM environment),
    EXISTS (SELECT 1 FROM sqlite_schema WHERE name = 'journal_settings_by_conversation')";

fn version_and_index(dir: &std::path::Path) -> (i64, bool) {
    database(dir)
        .query_row(INDEXED, [], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
}

async fn listed_revision(server: &TestServer) -> u64 {
    let list: ConversationList = server.client().get("/v1/conversations").await.json();

    list.conversations[0].settings_revision
}

#[tokio::test]
async fn v11_gains_the_settings_revision_index_and_keeps_every_revision() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    assert_eq!(set_subagents(&client, chat, "off").await.status, 200);

    let before = listed_revision(&server).await;

    server.stop();
    undo_to(&database(dir.path()), 11);

    assert_eq!(version_and_index(dir.path()), (11, false));

    let server = TestServer::start(dir.path(), adapter);

    assert_eq!(listed_revision(&server).await, before);
    assert!(before > 0);
    server.stop();

    assert_eq!(version_and_index(dir.path()), (SCHEMA_VERSION, true));
}
