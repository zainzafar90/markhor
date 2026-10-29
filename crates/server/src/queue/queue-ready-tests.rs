use rusqlite::Connection;

use super::*;
use crate::store::open_ddl::create_schema;

fn plan() -> String {
    let mut conn = Connection::open_in_memory().unwrap();
    let tx = conn.transaction().unwrap();

    create_schema(&tx).unwrap();

    let sql = format!(
        "EXPLAIN QUERY PLAN SELECT DISTINCT q.conversation_id FROM command_states q
         JOIN conversations c ON c.conversation_id = q.conversation_id WHERE {READY}"
    );
    let mut statement = tx.prepare(&sql).unwrap();
    let rows = statement
        .query_map([], |row| row.get::<_, String>(3))
        .unwrap();

    rows.map(Result::unwrap).collect::<Vec<_>>().join("\n")
}

#[test]
fn the_unknown_steer_lookup_uses_its_index_never_a_scan_of_all_commands() {
    let plan = plan();
    let unknown = plan
        .lines()
        .filter(|line| line.contains("USING INDEX command_states_unknown"))
        .count();

    assert!(unknown >= 1, "{plan}");
    assert!(!plan.lines().any(|line| line.contains("SCAN u")), "{plan}");
}

#[test]
fn a_chat_with_later_queued_sends_keeps_its_first_sends_compare_group() {
    let mut conn = Connection::open_in_memory().unwrap();
    let tx = conn.transaction().unwrap();
    let chat = ConversationId::new_v7();

    create_schema(&tx).unwrap();
    tx.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model,
             native_session_id, last_activity_at, harness)
         VALUES (?1, 'chat', '/tmp', 'default', 'native', 'now', 'fake')",
        [chat.to_string()],
    )
    .unwrap();

    for position in 1..=2 {
        let command = format!("command-{position}");

        tx.execute(
            "INSERT INTO journal (seq, generation, conversation_id, type, envelope)
            VALUES (?1, 1, ?2, 'command.accepted', '{}')",
            rusqlite::params![position, chat.to_string()],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO receipts (command_id, conversation_id, kind, fingerprint, text,
                 queue_position, seq, revision, accepted_at, harness, snapshot_model, cwd)
             VALUES (?1, ?2, 'queue_next', 'f', 'hi', ?3, ?3, ?3, 'now', 'fake', 'default', '/tmp')",
            rusqlite::params![command, chat.to_string(), position],
        ).unwrap();
        tx.execute(
            "INSERT INTO command_states (command_id, conversation_id, queue_position, status)
             VALUES (?1, ?2, ?3, 'queued')",
            rusqlite::params![command, chat.to_string(), position],
        )
        .unwrap();
    }

    tx.execute(
        "INSERT INTO chat_groups (group_id, fingerprint, title, placement, created_at)
        VALUES ('compare', 'f', 'compare', 'in_folder', 'now')",
        [],
    )
    .unwrap();
    tx.execute(
        "INSERT INTO chat_group_members (group_id, position, conversation_id, command_id,
        label, harness, state) VALUES ('compare', 0, ?1, 'command-1', 'fake', 'fake', 'started')",
        [chat.to_string()],
    )
    .unwrap();

    let ready = ready_conversations(&tx).unwrap();

    assert_eq!(ready.len(), 1);
    assert_eq!(ready[0].id, chat);
    assert_eq!(ready[0].group.as_deref(), Some("compare"));
}
