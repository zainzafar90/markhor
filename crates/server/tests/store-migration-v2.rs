#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{APPROVAL_DIRECTIVE, Barriers, FakeAdapter};
use markhor_contract::block::ConversationList;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::ids::ConversationId;
use markhor_server::SCHEMA_VERSION;
use rusqlite::Connection;
use serde_json::json;

use support::approval::{approval_status, decide, wait_approval};
use support::flow::{send_new, wait_status};
use support::server::TestServer;

const V2_SCHEMA: &str = include_str!("fixtures/schema-v2.sql");
const ENV: &str = "01920000-0000-7000-8000-00000000e001";
const CONVERSATION: &str = "01920000-0000-7000-8000-00000000c001";
const AT: &str = "2026-10-24T03:00:00.000Z";

/* a database exactly as v2 left it */
fn write_v2_database(path: &std::path::Path) {
    let conn = Connection::open(path).unwrap();
    let created = json!({
        "environment_id": ENV, "journal_generation": 1, "seq": 1,
        "conversation_id": CONVERSATION, "run_id": null, "command_id": null, "at": AT,
        "type": "conversation.created",
        "data": { "title": "Old chat", "default_model": "default", "cwd": "/tmp", "harness": "fake" },
    });

    conn.execute_batch("PRAGMA journal_mode = WAL;").unwrap();
    conn.execute_batch(V2_SCHEMA).unwrap();
    conn.execute("INSERT INTO environment VALUES (1, ?1, 1, 2)", [ENV])
        .unwrap();
    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model, native_session_id,
             revision, next_queue_position, next_ordinal, last_activity_at, harness)
         VALUES (?1, 'Old chat', '/tmp', 'default', 'generated-v2', 1, 1, 1, ?2, 'fake')",
        [CONVERSATION, AT],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO journal (seq, generation, conversation_id, type, envelope)
         VALUES (1, 1, ?1, 'conversation.created', ?2)",
        [CONVERSATION, &created.to_string()],
    )
    .unwrap();
}

#[tokio::test]
async fn a_v2_database_gains_approvals_and_keeps_its_data() {
    let dir = tempfile::tempdir().unwrap();

    write_v2_database(&dir.path().join("markhor.sqlite3"));

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let conversation = ConversationId(uuid::Uuid::parse_str(CONVERSATION).unwrap());
    let list: ConversationList = client.get("/v1/conversations").await.json();

    assert_eq!(list.conversations[0].title, "Old chat");

    let command = send_new(
        &client,
        conversation,
        &format!("{APPROVAL_DIRECTIVE} upgrade"),
    )
    .await;
    let approval_id = wait_approval(&client, conversation).await;

    assert_eq!(decide(&client, approval_id, "allow").await.status, 200);
    wait_status(&client, conversation, command, CommandStatus::Completed).await;
    assert_eq!(
        approval_status(&client, conversation).await,
        ApprovalStatus::Allowed
    );
    server.stop();

    let conn = Connection::open(dir.path().join("markhor.sqlite3")).unwrap();
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let approvals: i64 = conn
        .query_row("SELECT COUNT(*) FROM approvals", [], |row| row.get(0))
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(approvals, 1);
}
