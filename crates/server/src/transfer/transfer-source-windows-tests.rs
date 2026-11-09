use std::time::Instant;

use markhor_contract::ids::{ConversationId, TransferId};
use rusqlite::{Connection, params};

use super::Windows;
use crate::store::open::open_writer;
use crate::transfer::source_blocks::window;

const BLOCKS: i64 = 10_000;
const PAGES: u32 = 40;

fn large_chat() -> (tempfile::TempDir, Connection, ConversationId) {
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
        params![id.to_string(), BLOCKS],
    )
    .unwrap();

    (dir, conn, id)
}

#[test]
fn every_page_after_the_first_reuses_the_count() {
    let (_dir, conn, chat) = large_chat();
    let windows = Windows::default();
    let tid = TransferId::new_v7();
    let first = windows.of(&conn, tid, chat).unwrap();

    conn.execute(
        "INSERT INTO blocks (conversation_id, ordinal, block_id, kind, text)
         VALUES (?1, ?2, 'late', 'assistant_text', 'x')",
        params![chat.to_string(), BLOCKS + 1],
    )
    .unwrap();

    assert_eq!(windows.of(&conn, tid, chat).unwrap().counted, first.counted);

    windows.forget(tid);

    assert_eq!(
        windows.of(&conn, tid, chat).unwrap().counted,
        first.counted + 1
    );
}

#[test]
fn counting_once_beats_counting_per_page_on_a_large_chat() {
    let (_dir, conn, chat) = large_chat();
    let windows = Windows::default();
    let tid = TransferId::new_v7();
    let started = Instant::now();

    for _ in 0..PAGES {
        window(&conn, chat).unwrap();
    }

    let per_page = started.elapsed();
    let started = Instant::now();

    for _ in 0..PAGES {
        windows.of(&conn, tid, chat).unwrap();
    }

    assert!(started.elapsed() * 4 < per_page, "{per_page:?}");
}
