#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::adapter::AdapterEvent;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::{Event, EventEnvelope};
use markhor_contract::ids::ConversationId;
use markhor_contract::usage::{TokenCounts, Usage, UsageCompleteness, UsageScope};
use markhor_server::SCHEMA_VERSION;
use serde_json::{Value, json};

use support::flow::{create_conversation, journal, send_new, wait_status};
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

fn turn_with_usage() -> Script {
    Script::new()
        .session()
        .text("Hi")
        .step(Step::Emit(AdapterEvent::Usage(Usage {
            scope: UsageScope::Tree,
            completeness: UsageCompleteness::Complete,
            run: Some(counts(1200)),
            session: None,
            models: Vec::new(),
        })))
        .completed()
}

fn counts(uncached: u64) -> TokenCounts {
    TokenCounts {
        uncached_input_tokens: uncached,
        cache_read_tokens: Some(1000),
        output_tokens: 4,
        ..TokenCounts::default()
    }
}

fn usage_of(events: &[EventEnvelope], id: ConversationId) -> Usage {
    events
        .iter()
        .filter(|event| event.conversation_id == Some(id))
        .find_map(|event| match &event.event {
            Event::RunUsage(usage) => Some(usage.clone()),
            _ => None,
        })
        .unwrap()
}

#[tokio::test]
async fn v8_usage_events_gain_explicit_fields_per_agent() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(turn_with_usage());
    adapter.push_script(turn_with_usage());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let mut chats = Vec::new();

    for _ in 0..2 {
        let chat = create_conversation(&client).await;
        let command = send_new(&client, chat, "count tokens").await;

        wait_status(&client, chat, command, CommandStatus::Completed).await;
        chats.push(chat);
    }

    server.stop();

    let old = database(dir.path());
    let codex = chats[1];

    undo_to(&old, 8);
    old.execute(
        "UPDATE conversations SET harness = 'codex' WHERE conversation_id = ?1",
        [codex.to_string()],
    )
    .unwrap();

    let stored: Value = old
        .query_row(
            "SELECT envelope FROM journal WHERE type = 'run.usage' LIMIT 1",
            [],
            |row| row.get::<_, String>(0),
        )
        .map(|text| serde_json::from_str(&text).unwrap())
        .unwrap();

    assert_eq!(
        stored["data"],
        json!({ "input_tokens": 1200, "output_tokens": 4, "cache_read_tokens": 1000,
                "cache_write_tokens": null })
    );
    drop(old);

    let server = TestServer::start(dir.path(), adapter);
    let events = journal(&server.client()).await;
    let expected = |uncached| Usage {
        scope: UsageScope::SelfOnly,
        completeness: UsageCompleteness::ChildrenUnknown,
        run: Some(counts(uncached)),
        session: None,
        models: Vec::new(),
    };

    assert_eq!(usage_of(&events, chats[0]), expected(1200));
    assert_eq!(usage_of(&events, codex), expected(200));
    server.stop();

    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
}
