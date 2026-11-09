use markhor_contract::ids::ConversationId;
use markhor_contract::transfer::RefusalReason;
use rusqlite::{Connection, params};

use super::read_chat;
use crate::store::open::open_writer;
use crate::transfer::source_plan::{chat_refusals, counts};

fn chat_with_blocks(blocks: i64) -> (tempfile::TempDir, Connection, ConversationId) {
    let dir = tempfile::tempdir().unwrap();
    let (conn, _) = open_writer(&dir.path().join("markhor.db")).unwrap();
    let id = ConversationId::new_v7();

    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model, native_session_id,
             last_activity_at, harness)
         VALUES (?1, 't', '/w', 'default', 's', 'now', 'fake')",
        params![id.to_string()],
    )
    .unwrap();

    conn.execute(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < ?2)
         INSERT INTO blocks (conversation_id, ordinal, block_id, kind, text)
         SELECT ?1, i, 'b' || i, 'assistant_text', 'x' FROM n",
        params![id.to_string(), blocks],
    )
    .unwrap();

    (dir, conn, id)
}

#[test]
fn a_chat_at_the_cap_is_read_whole() {
    let (_dir, conn, id) = chat_with_blocks(10_000);
    let read = read_chat(&conn, id, None).unwrap();

    assert_eq!(read.window.total, 10_000);
}

#[test]
fn a_chat_over_the_cap_is_read_and_refused_by_the_plan() {
    let (_dir, conn, id) = chat_with_blocks(10_001);
    let read = read_chat(&conn, id, None).unwrap();
    let moves = counts(&read);
    let refusals = chat_refusals(&read, &moves);

    assert_eq!(refusals.len(), 1);
    assert_eq!(refusals[0].reason, RefusalReason::ChatTooLong);
    assert!(refusals[0].message.contains("10,000"), "{:?}", refusals[0]);
}

#[test]
fn a_chat_at_the_cap_has_no_length_refusal() {
    let (_dir, conn, id) = chat_with_blocks(10_000);
    let read = read_chat(&conn, id, None).unwrap();

    assert!(chat_refusals(&read, &counts(&read)).is_empty());
}
