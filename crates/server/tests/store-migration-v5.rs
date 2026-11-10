#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::ConversationList;
use markhor_contract::ids::ConversationId;
use markhor_server::SCHEMA_VERSION;
use serde_json::json;

use support::flow::{create_conversation, send_new};
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

/* v6 and v7 only added these */
const BACK_TO_V5: &str = "
DROP TABLE questions;
ALTER TABLE conversations DROP COLUMN title_source;
UPDATE environment SET schema_version = 5;
";

#[tokio::test]
async fn a_v5_database_gains_title_sources_and_keeps_titles() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let fresh = create_conversation(&client).await;
    let named = ConversationId::new_v7();
    let body = json!({ "conversation_id": named, "title": "Old plan" });

    assert_eq!(client.post("/v1/conversations", &body).await.status, 201);
    server.stop();
    let old_database = database(dir.path());

    undo_to(&old_database, 7);
    old_database.execute_batch(BACK_TO_V5).unwrap();
    drop(old_database);

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();

    send_new(&client, fresh, "Migrated first message").await;
    send_new(&client, named, "Should not retitle").await;

    let list: ConversationList = client.get("/v1/conversations").await.json();
    let title = |id: ConversationId| {
        list.conversations
            .iter()
            .find(|summary| summary.conversation_id == id)
            .map(|summary| summary.title.clone())
            .unwrap()
    };

    assert_eq!(title(fresh), "Migrated first message");
    assert_eq!(title(named), "Old plan");

    let (version, sources): (i64, String) = database(dir.path())
        .query_row(
            "SELECT (SELECT schema_version FROM environment),
                 (SELECT group_concat(COALESCE(title_source, 'none'), ',') FROM
                     (SELECT title_source FROM conversations ORDER BY title))",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(sources, "auto,none");
}
