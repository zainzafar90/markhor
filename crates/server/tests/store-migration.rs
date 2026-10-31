#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::ConversationList;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::{CreatedFacts, Event};
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, NativeSessionId};
use markhor_contract::search::SearchResults;
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use serde_json::json;

use support::flow::{journal, send_new, wait_status};
use support::server::TestServer;

const V1_SCHEMA: &str = include_str!("fixtures/schema-v1.sql");
const ENV: &str = "01920000-0000-7000-8000-00000000e001";
const CONVERSATION: &str = "01920000-0000-7000-8000-00000000c001";
const COMMAND: &str = "01920000-0000-7000-8000-00000000a001";
const RUN: &str = "01920000-0000-7000-8000-00000000b001";
const AT: &str = "2026-10-24T03:00:00.000Z";

fn envelope(seq: u64, run: bool, kind: &str, data: serde_json::Value) -> String {
    json!({
        "environment_id": ENV, "journal_generation": 1, "seq": seq,
        "conversation_id": CONVERSATION, "run_id": run.then_some(RUN),
        "command_id": (seq > 1).then_some(COMMAND), "at": AT, "type": kind, "data": data,
    })
    .to_string()
}

/* a database exactly as wave 1 left it */
fn write_v1_database(path: &std::path::Path) {
    let conn = Connection::open(path).unwrap();
    let snapshot = json!({ "harness": "fake", "model": "default", "cwd": "/tmp" });

    let accepted = json!({
        "command_id": COMMAND, "conversation_id": CONVERSATION, "kind": "queue_next",
        "fingerprint": "f", "queue_position": 1, "seq": 2, "revision": 2, "accepted_at": AT,
        "settings_snapshot": snapshot, "text": "hello from version one",
    });

    let events = [
        envelope(
            1,
            false,
            "conversation.created",
            json!({ "title": "Old chat", "default_model": "default", "cwd": "/tmp" }),
        ),
        envelope(2, false, "command.accepted", accepted),
        envelope(
            3,
            true,
            "run.started",
            json!({ "native_session_id": "old-session", "model": "fake-model" }),
        ),
        envelope(
            4,
            true,
            "run.ended",
            json!({ "status": "completed", "error": null }),
        ),
    ];

    conn.execute_batch("PRAGMA journal_mode = WAL;").unwrap();
    conn.execute_batch(V1_SCHEMA).unwrap();

    conn.execute("INSERT INTO environment VALUES (1, ?1, 1, 1)", [ENV])
        .unwrap();

    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model, native_session_id,
             session_started, revision, next_queue_position, next_ordinal, last_activity_at)
         VALUES (?1, 'Old chat', '/tmp', 'default', 'generated-v1', 1, 4, 2, 4, ?2)",
        [CONVERSATION, AT],
    )
    .unwrap();

    for (index, event) in events.iter().enumerate() {
        let kind: serde_json::Value = serde_json::from_str(event).unwrap();

        conn.execute(
            "INSERT INTO journal (seq, generation, conversation_id, run_id, command_id, type, envelope)
             VALUES (?1, 1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                index + 1,
                CONVERSATION,
                kind["run_id"].as_str(),
                kind["command_id"].as_str(),
                kind["type"].as_str().unwrap(),
                event
            ],
        )
        .unwrap();
    }

    conn.execute_batch(&format!(
        "INSERT INTO receipts VALUES ('{COMMAND}', '{CONVERSATION}', 'queue_next', 'f',
             'hello from version one', NULL, NULL, 1, 2, 2, '{AT}', 'fake', 'default', '/tmp');
         INSERT INTO command_states VALUES ('{COMMAND}', '{CONVERSATION}', 1, 'completed', '{RUN}', NULL);
         INSERT INTO blocks (conversation_id, ordinal, block_id, command_id, kind, text)
             VALUES ('{CONVERSATION}', 1, 'cmd:{COMMAND}', '{COMMAND}', 'user_text', 'hello from version one');
         INSERT INTO blocks (conversation_id, ordinal, block_id, run_id, kind, text)
             VALUES ('{CONVERSATION}', 2, 'txt:{RUN}:0', '{RUN}', 'assistant_text', 'migrated words');
         INSERT INTO blocks (conversation_id, ordinal, block_id, run_id, kind, run_status)
             VALUES ('{CONVERSATION}', 3, 'run:{RUN}', '{RUN}', 'run_status', 'completed');"
    ))
    .unwrap();
}

#[tokio::test]
async fn a_v1_database_migrates_harness_session_journal_and_search() {
    let dir = tempfile::tempdir().unwrap();

    write_v1_database(&dir.path().join("markhor.sqlite3"));

    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = ConversationId(uuid::Uuid::parse_str(CONVERSATION).unwrap());
    let list: ConversationList = client.get("/v1/conversations").await.json();

    assert_eq!(
        list.conversations[0].harness,
        Harness::Fake,
        "from receipts"
    );

    let found: SearchResults = client.get("/v1/search?q=migrated").await.json();

    assert_eq!(found.hits.len(), 1, "backfilled index");
    assert_eq!(found.hits[0].ordinal, 2);

    let events = journal(&client).await;

    assert!(matches!(
        events[0].event,
        Event::ConversationCreated(CreatedFacts {
            harness: Harness::Fake,
            ..
        })
    ));

    let next = send_new(&client, conversation, "after the upgrade").await;

    wait_status(&client, conversation, next, CommandStatus::Completed).await;

    let start = adapter.starts().pop().unwrap();

    assert!(start.resume);

    assert_eq!(
        start.native_session_id,
        NativeSessionId("old-session".into())
    );

    let found: SearchResults = client.get("/v1/search?q=upgrade").await.json();

    assert_eq!(found.hits.len(), 2, "new blocks are indexed too");
    server.stop();

    let conn = Connection::open(dir.path().join("markhor.sqlite3")).unwrap();

    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    let old_column: bool = conn
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM pragma_table_info('conversations') WHERE name = 'session_started')",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert!(!old_column);

    assert!(
        conn.execute("UPDATE journal SET type = 'x'", []).is_err(),
        "journal is append-only again"
    );
}
