use std::collections::HashMap;
use std::time::Duration;

use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use super::*;
use crate::find::corpus::{queries, texts};
use crate::find::count::count_matches;
use crate::find::text::shown_recount;
use crate::find::visible::visible_text;
use crate::find::vocab::index_counts;
use crate::history::block_write::{BlockRow, append_block_text, insert_block};
use crate::store::open::open_writer;

fn database() -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let (conn, _) = open_writer(&dir.path().join("markhor.db")).unwrap();

    (dir, conn)
}

fn chat(conn: &Connection) -> ConversationId {
    let id = ConversationId::new_v7();

    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model, native_session_id,
             last_activity_at, harness)
         VALUES (?1, 't', '/w', 'default', 's', 'now', 'fake')",
        params![id.to_string()],
    )
    .unwrap();

    id
}

fn row(id: String, kind: &'static str, text: &str) -> BlockRow {
    BlockRow {
        block_id: id,
        kind,
        text: Some(text.to_owned()),
        ..BlockRow::default()
    }
}

/* two chars per delta: marks split across chunks */
fn stream(conn: &Connection, chat: ConversationId, id: &str, text: &str) {
    let chars: Vec<char> = text.chars().collect();

    for chunk in chars.chunks(2) {
        let chunk: String = chunk.iter().collect();

        append_block_text(conn, chat, row(id.to_owned(), "assistant_text", ""), &chunk).unwrap();
    }
}

/* every reply write path, plus a raw rewrite */
fn write(conn: &Connection, chat: ConversationId, at: usize, text: &str) {
    let id = format!("b{at}");

    match at % 4 {
        0 => insert_block(conn, chat, row(id, "assistant_text", text)).unwrap(),
        1 => stream(conn, chat, &id, text),
        2 => {
            insert_block(
                conn,
                chat,
                row(id.clone(), "assistant_text", "[x](seq) ```ts"),
            )
            .unwrap();
            conn.execute(
                "UPDATE blocks SET text = ?2 WHERE block_id = ?1",
                params![id, text],
            )
            .unwrap();
        }
        _ => insert_block(conn, chat, row(id, "user_text", text)).unwrap(),
    }
}

/* today's path: every matching reply, whole text */
fn full_recount(conn: &Connection, words: &[String], counts: &mut HashMap<i64, u32>) {
    let mut statement = conn
        .prepare(
            "SELECT rowid, text FROM blocks WHERE kind = 'assistant_text'
             AND rowid IN (SELECT rowid FROM block_search WHERE block_search MATCH ?1)",
        )
        .unwrap();
    let mut rows = statement
        .query(params![crate::find::query::phrase_expression(words)])
        .unwrap();

    while let Some(row) = rows.next().unwrap() {
        let (rowid, text): (i64, String) = (row.get(0).unwrap(), row.get(1).unwrap());

        match count_matches(&visible_text(&text), words) {
            0 => counts.remove(&rowid),
            count => counts.insert(rowid, count),
        };
    }
}

fn stale_marks(conn: &Connection) -> i64 {
    let mut statement = conn
        .prepare("SELECT h.marks, b.text FROM block_hidden h JOIN blocks b ON b.rowid = h.rowid")
        .unwrap();
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, Option<String>>(0)?, row.get::<_, String>(1)?))
        })
        .unwrap();

    rows.map(Result::unwrap)
        .filter(|(marks, text)| {
            marks
                .as_ref()
                .is_some_and(|marks| *marks != hidden_marks(text))
        })
        .count() as i64
}

#[test]
fn stored_marks_count_like_the_full_text_on_every_write_path() {
    let (_dir, conn) = database();
    let tx = conn.unchecked_transaction().unwrap();
    let chat = chat(&tx);

    for (at, text) in texts().iter().enumerate() {
        write(&tx, chat, at, text);
    }

    assert_eq!(stale_marks(&tx), 0);

    for words in queries() {
        let mut stored = index_counts(&tx, &words, &|_| true).unwrap();
        let mut full = stored.clone();

        shown_recount(&tx, &words, &|_| true, &mut stored).unwrap();
        full_recount(&tx, &words, &mut full);
        assert_eq!(stored, full, "{words:?}");
    }
}

#[test]
fn only_raw_rewrites_wait_for_marks_until_open_fills_them() {
    let (_dir, conn) = database();
    let chat = chat(&conn);

    for (at, text) in ["a ```ts", "b ```ts", "c ```ts", "d"].iter().enumerate() {
        write(&conn, chat, at, text);
    }

    let pending = |conn: &Connection| -> Vec<i64> {
        conn.prepare("SELECT rowid FROM block_hidden WHERE marks IS NULL")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };

    assert_eq!(pending(&conn).len(), 1);
    fill_chat_marks(&conn, &chat.to_string()).unwrap();
    assert!(pending(&conn).is_empty());
    assert_eq!(stale_marks(&conn), 0);
}

#[test]
fn the_open_fill_resumes_from_its_cursor_and_ends() {
    let (_dir, mut conn) = database();
    let chat = chat(&conn);

    for at in 0..1_100 {
        insert_block(
            &conn,
            chat,
            row(format!("b{at}"), "assistant_text", "x ```ts"),
        )
        .unwrap();
    }

    conn.execute_batch(
        "UPDATE block_hidden SET marks = NULL WHERE rowid > 600;
         INSERT INTO block_hidden_fill (id, after) VALUES (1, 600);",
    )
    .unwrap();

    assert_eq!(fill_pending_marks(&mut conn, Duration::MAX).unwrap(), 500);
    assert_eq!(fill_pending_marks(&mut conn, Duration::MAX).unwrap(), 0);
    assert_eq!(stale_marks(&conn), 0);
}

#[test]
fn a_fill_past_its_budget_stops_and_the_next_open_resumes() {
    let (dir, mut conn) = database();
    let chat = chat(&conn);

    for at in 0..1_100 {
        insert_block(
            &conn,
            chat,
            row(format!("b{at}"), "assistant_text", "x ```ts"),
        )
        .unwrap();
    }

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
