use std::time::Duration;

use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use super::fill_pending_marks;
use super::tests::{chat, database, row, stale_marks};
use crate::history::block_write::insert_block;
use crate::store::open::open_writer;

fn replies(conn: &Connection, chat: ConversationId, count: usize) {
    for at in 0..count {
        insert_block(
            conn,
            chat,
            row(format!("b{at}"), "assistant_text", "x ```ts"),
        )
        .unwrap();
    }
}

#[test]
fn the_open_fill_resumes_from_its_cursor_and_ends() {
    let (_dir, mut conn) = database();

    replies(&conn, chat(&conn), 1_100);
    conn.execute_batch(
        "UPDATE block_hidden SET marks = NULL WHERE rowid > 600;
         INSERT INTO block_hidden_fill (id, after) VALUES (1, 601);",
    )
    .unwrap();

    assert_eq!(fill_pending_marks(&mut conn, Duration::MAX).unwrap(), 500);
    assert_eq!(fill_pending_marks(&mut conn, Duration::MAX).unwrap(), 0);
    assert_eq!(stale_marks(&conn), 0);
}

#[test]
fn the_open_fill_reads_the_lowest_rowid() {
    let (_dir, mut conn) = database();
    let chat = chat(&conn);

    conn.execute(
        "INSERT INTO blocks (rowid, conversation_id, ordinal, block_id, kind, text)
         VALUES (-9223372036854775808, ?1, 1, 'low', 'assistant_text', 'x ```ts')",
        params![chat.to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO block_hidden_fill (id, after) VALUES (1, -9223372036854775808)",
        [],
    )
    .unwrap();

    assert_eq!(fill_pending_marks(&mut conn, Duration::MAX).unwrap(), 1);
    assert_eq!(stale_marks(&conn), 0);
}

#[test]
fn a_fill_past_its_budget_stops_and_the_next_open_resumes() {
    let (dir, mut conn) = database();

    replies(&conn, chat(&conn), 1_100);
    conn.execute_batch(
        "UPDATE block_hidden SET marks = NULL;
         INSERT INTO block_hidden_fill (id, after) VALUES (1, 0);",
    )
    .unwrap();

    assert_eq!(fill_pending_marks(&mut conn, Duration::ZERO).unwrap(), 512);
    drop(conn);

    let (conn, _) = open_writer(&dir.path().join("markhor.db")).unwrap();
    let left: i64 = conn
        .query_row(
            "SELECT (SELECT COUNT(*) FROM block_hidden WHERE marks IS NULL)
                + (SELECT COUNT(*) FROM block_hidden_fill)",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(left, 0);
    assert_eq!(stale_marks(&conn), 0);
}
