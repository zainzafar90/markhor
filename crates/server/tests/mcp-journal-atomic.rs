#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use support::mcp_chats::*;

const BLOCK_JOURNAL: &str = "CREATE TRIGGER mcp_journal_fault BEFORE INSERT ON journal
     WHEN NEW.type = 'mcp.tool_called' BEGIN SELECT RAISE(FAIL, 'journal fault'); END;";

#[tokio::test]
async fn a_write_tool_whose_journal_row_fails_changes_nothing_and_says_so() {
    let (world, lead) = start_with_lead().await;

    world.database().execute_batch(BLOCK_JOURNAL).unwrap();

    let reply = lead
        .mcp
        .call("create_chat", create("k1", "[fake:hang] child"))
        .await;
    let listed = lead.mcp.ok("list_chats", json!({})).await;

    assert!(reply.is_error, "{}", reply.text);
    assert_eq!(listed["chats"].as_array().unwrap().len(), 1, "{listed}");
    world.server.stop();
}

#[tokio::test]
async fn a_read_tool_whose_journal_row_fails_still_returns_its_result() {
    let (world, lead) = start_with_lead().await;

    world.database().execute_batch(BLOCK_JOURNAL).unwrap();

    let me = lead.mcp.call("whoami", json!({})).await;

    assert!(!me.is_error, "{}", me.text);
    world.server.stop();
}

#[tokio::test]
async fn a_write_tool_leaves_exactly_one_journal_row_per_call() {
    let (world, lead) = start_with_lead().await;
    let child = child_of(&lead, "k1", "[fake:hang] child").await;

    lead.mcp
        .ok(
            "send_message",
            json!({ "key": "m1", "chat_id": child, "text": "more" }),
        )
        .await;

    let rows: i64 = world
        .database()
        .query_row(
            "SELECT COUNT(*) FROM journal WHERE type = 'mcp.tool_called'",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(rows, 2);
    world.server.stop();
}
