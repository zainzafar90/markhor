#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::timeline::TimelineTurns;
use markhor_server::SCHEMA_VERSION;

use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

const PLAN: &str = "EXPLAIN QUERY PLAN SELECT ordinal FROM blocks
    WHERE conversation_id = 'x' AND kind = 'user_text' ORDER BY ordinal";

#[tokio::test]
async fn a_v18_server_gains_the_user_turn_index_and_keeps_its_turns() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;

    for text in ["one", "two"] {
        let command = send_new(&client, chat, text).await;

        wait_status(&client, chat, command, CommandStatus::Completed).await;
    }

    server.stop();
    undo_to(&database(dir.path()), 18);

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let turns: TimelineTurns = server
        .client()
        .get(&format!("/v1/conversations/{chat}/turns?slots=10"))
        .await
        .json();
    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let plan: String = conn.query_row(PLAN, [], |row| row.get(3)).unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(turns.turns, 2);
    assert!(plan.contains("blocks_user_turns"), "{plan}");
}
