#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::block::{BlockKind, BlockPage};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use markhor_contract::tool_facts::{ToolFacts, ToolKind};
use markhor_server::SCHEMA_VERSION;
use support::flow::{create_conversation, journal, page, send_new, wait_status};
use support::recovery::database;
use support::server::TestServer;

fn tool_facts(page: &BlockPage) -> ToolFacts {
    page.blocks
        .iter()
        .find_map(|block| match &block.kind {
            BlockKind::Tool { facts, .. } => Some(facts.clone()),
            _ => None,
        })
        .unwrap()
}

fn big_write() -> String {
    let content = "line\\n".repeat(2000);

    format!("{{\"file_path\":\"/w/big.ts\",\"content\":\"{content}\"}}")
}

async fn run_write(dir: &std::path::Path) -> (TestServer, ConversationId) {
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .tool_call("t1", "Write", &big_write())
            .tool_result("t1", false, "ok")
            .completed(),
    );

    let server = TestServer::start(dir, adapter);
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, "write").await;

    wait_status(&client, conversation, command, CommandStatus::Completed).await;

    (server, conversation)
}

#[tokio::test]
async fn a_cut_input_still_gives_the_block_and_event_their_facts() {
    let dir = tempfile::tempdir().unwrap();
    let (server, conversation) = run_write(dir.path()).await;
    let client = server.client();
    let facts = tool_facts(&page(&client, conversation).await);

    assert_eq!(facts.kind, ToolKind::Edit);
    assert_eq!(facts.target.as_deref(), Some("/w/big.ts"));
    assert_eq!(facts.added, Some(2000));

    let events = journal(&client).await;
    let call = events.iter().find_map(|envelope| match &envelope.event {
        Event::RunToolCall(call) => Some(call.clone()),
        _ => None,
    });

    assert_eq!(call.unwrap().facts, facts);
}

#[tokio::test]
async fn upgrading_v50_reads_old_tool_rows_as_default_facts() {
    let dir = tempfile::tempdir().unwrap();

    let (server, conversation) = run_write(dir.path()).await;

    server.stop();

    let conn = database(dir.path());

    conn.execute_batch("ALTER TABLE blocks DROP COLUMN tool_facts")
        .unwrap();
    conn.execute_batch("UPDATE environment SET schema_version = 50")
        .unwrap();
    drop(conn);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert!(tool_facts(&page(&client, conversation).await).is_default());
}

/* a journal from before facts existed carries none */
fn strip_facts(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            if map.contains_key("input_preview") {
                map.remove("facts");
            }
            map.values_mut().for_each(strip_facts);
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(strip_facts),
        _ => {}
    }
}

#[tokio::test]
async fn rebuilding_a_legacy_large_write_reads_the_whole_input_blob() {
    let dir = tempfile::tempdir().unwrap();
    let (server, conversation) = run_write(dir.path()).await;

    server.stop();

    let conn = database(dir.path());
    let rows: Vec<(i64, String)> = conn
        .prepare("SELECT seq, envelope FROM journal WHERE envelope LIKE '%input_preview%'")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();

    conn.execute_batch("DROP TRIGGER journal_no_update")
        .unwrap();

    for (seq, envelope) in rows {
        let mut value: serde_json::Value = serde_json::from_str(&envelope).unwrap();

        strip_facts(&mut value);
        conn.execute(
            "UPDATE journal SET envelope = ?2 WHERE seq = ?1",
            rusqlite::params![seq, value.to_string()],
        )
        .unwrap();
    }
    conn.execute_batch("DELETE FROM block_search; DELETE FROM blocks")
        .unwrap();
    drop(conn);

    let args: [&std::ffi::OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];
    let output = support::binary::markhor_cli(&args).await;

    assert!(output.status.success());

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let facts = tool_facts(&page(&server.client(), conversation).await);

    assert_eq!(facts.target.as_deref(), Some("/w/big.ts"));
    assert_eq!(facts.added, Some(2000));
}
