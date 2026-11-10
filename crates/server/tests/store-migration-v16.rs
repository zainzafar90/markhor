#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::SCHEMA_VERSION;
use serde_json::json;

use support::flow::create_conversation;
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

#[tokio::test]
async fn a_v15_server_upgrades_with_an_empty_push_table_and_keeps_its_chats() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    create_conversation(&server.client()).await;
    server.stop();
    undo_to(&database(dir.path()), 15);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let body = json!({
        "endpoint": "https://fcm.googleapis.com/wp/x",
        "keys": {
            "p256dh": "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4",
            "auth": "BTBZMqHH6r4Tts7J_aSIgg"
        }
    });
    let (version, chats): (i64, i64) = database(dir.path())
        .query_row(
            "SELECT (SELECT schema_version FROM environment), (SELECT COUNT(*) FROM conversations)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!((version, chats), (SCHEMA_VERSION, 1));
    assert_eq!(
        server
            .client()
            .post("/v1/push/subscriptions", &body)
            .await
            .status,
        200
    );
    server.stop();
}
