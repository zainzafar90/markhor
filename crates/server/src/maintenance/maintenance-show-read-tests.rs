use super::*;

#[test]
fn rewound_messages_are_not_shown() {
    let conn = Connection::open_in_memory().unwrap();

    conn.execute_batch(
        "CREATE TABLE blocks (conversation_id TEXT, ordinal INTEGER, kind TEXT, text TEXT, rewind_id TEXT);
         INSERT INTO blocks VALUES ('c', 1, 'user_text', 'kept', NULL);
         INSERT INTO blocks VALUES ('c', 2, 'assistant_text', 'undone', 'r1');",
    )
    .unwrap();

    let shown = read_messages(&conn, "c", 10).unwrap();

    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].text, "kept");
}
