use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use super::copy_capped;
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

fn blocks(conn: &Connection, source: ConversationId, kinds: &[(&str, &str)]) {
    for (at, (kind, text)) in kinds.iter().enumerate() {
        conn.execute(
            "INSERT INTO blocks (conversation_id, ordinal, block_id, kind, text)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                source.to_string(),
                at as i64 + 1,
                format!("b{at}"),
                kind,
                text
            ],
        )
        .unwrap();
    }
}

fn texts(conn: &Connection, chat: ConversationId) -> Vec<String> {
    conn.prepare("SELECT kind || ':' || COALESCE(text, '') FROM blocks WHERE conversation_id = ?1 ORDER BY ordinal")
        .unwrap()
        .query_map(params![chat.to_string()], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

const SIX: [(&str, &str); 6] = [
    ("user_text", "u1"),
    ("assistant_text", "a1"),
    ("user_text", "u2"),
    ("assistant_text", "a2"),
    ("user_text", "u3"),
    ("assistant_text", "a3"),
];

#[test]
fn a_small_chat_is_copied_whole_up_to_the_turn_and_ends_with_the_seam() {
    let (_dir, conn) = database();
    let (source, copy) = (chat(&conn), chat(&conn));

    blocks(&conn, source, &SIX);

    let done = copy_capped(&conn, (source, copy), 4, "Source chat", 10).unwrap();

    assert_eq!((done.copied, done.truncated), (4, false));
    assert_eq!(
        texts(&conn, copy),
        [
            "user_text:u1",
            "assistant_text:a1",
            "user_text:u2",
            "assistant_text:a2"
        ]
        .into_iter()
        .map(str::to_owned)
        .chain([format!("fork_seam:{source}")])
        .collect::<Vec<_>>()
    );
}

#[test]
fn past_the_cap_the_newest_blocks_and_the_first_message_are_kept() {
    let (_dir, conn) = database();
    let (source, copy) = (chat(&conn), chat(&conn));

    blocks(&conn, source, &SIX);

    let done = copy_capped(&conn, (source, copy), 6, "Source chat", 4).unwrap();
    let kept = texts(&conn, copy);

    assert_eq!((done.copied, done.truncated), (4, true));
    assert_eq!(
        &kept[..4],
        [
            "user_text:u1",
            "assistant_text:a2",
            "user_text:u3",
            "assistant_text:a3"
        ]
    );
}

#[test]
fn folded_blocks_are_not_copied() {
    let (_dir, conn) = database();
    let (source, copy) = (chat(&conn), chat(&conn));

    blocks(&conn, source, &SIX);
    conn.execute(
        "UPDATE blocks SET rewind_id = 'r' WHERE ordinal > 2",
        params![],
    )
    .unwrap();

    let done = copy_capped(&conn, (source, copy), 6, "Source chat", 10).unwrap();

    assert_eq!(done.copied, 2);
}

#[test]
fn copies_link_to_no_command_run_or_blob() {
    let (_dir, conn) = database();
    let (source, copy) = (chat(&conn), chat(&conn));

    blocks(&conn, source, &SIX);
    conn.execute(
        "UPDATE blocks SET command_id = 'c', run_id = 'r', blob_id = 'b'",
        params![],
    )
    .unwrap();
    copy_capped(&conn, (source, copy), 6, "Source chat", 10).unwrap();

    let linked: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM blocks WHERE conversation_id = ?1
             AND (command_id IS NOT NULL OR run_id IS NOT NULL OR blob_id IS NOT NULL)",
            params![copy.to_string()],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(linked, 0);
}
