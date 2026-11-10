#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::event::Event;
use markhor_server::SCHEMA_VERSION;
use serde_json::Value;

use support::flow::{create_conversation, journal, set_subagents};
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

const SETTINGS_DATA: &str = "SELECT json_extract(envelope, '$.data') FROM journal WHERE type = 'conversation.settings_changed'";

#[tokio::test]
async fn v10_settings_events_gain_the_unchanged_default_model() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    assert_eq!(set_subagents(&client, chat, "off").await.status, 200);
    server.stop();

    let old = database(dir.path());

    undo_to(&old, 10);

    let stored: String = old.query_row(SETTINGS_DATA, [], |row| row.get(0)).unwrap();

    assert_eq!(
        serde_json::from_str::<Value>(&stored).unwrap(),
        serde_json::json!({ "subagents": "off" })
    );
    drop(old);

    let server = TestServer::start(dir.path(), adapter);
    let events = journal(&server.client()).await;
    let changed = events.iter().find_map(|event| match &event.event {
        Event::ConversationSettingsChanged {
            subagents,
            default_model,
            ..
        } => Some((subagents.as_str(), default_model.clone())),
        _ => None,
    });

    assert_eq!(changed, Some(("off", "default".to_owned())));
    server.stop();

    let conn = database(dir.path());
    let (version, indexed): (i64, bool) = conn
        .query_row(
            "SELECT (SELECT schema_version FROM environment),
                 EXISTS (SELECT 1 FROM sqlite_schema WHERE name = 'journal_by_type')",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!((version, indexed), (SCHEMA_VERSION, true));
}
