use std::path::Path;
use std::time::Duration;

use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

pub const MESSAGES: usize = 50_000;

/* bulk fixture: 25k user and 25k assistant blocks */
pub fn seed_history(db: &Path, conversation: ConversationId) {
    let mut conn = Connection::open(db).unwrap();
    let tx = conn.transaction().unwrap();
    let conversation = conversation.to_string();

    let mut seq: i64 = tx
        .query_row("SELECT MAX(seq) FROM journal", [], |row| row.get(0))
        .unwrap();

    let user_text = "Please refactor the queue module and explain each step. ".repeat(4);
    let reply_text = "Here is the change, step by step, with the reasoning behind it. ".repeat(24);

    for turn in 0..MESSAGES / 2 {
        let command = uuid::Uuid::now_v7().to_string();
        let ordinal = (turn * 2 + 1) as i64;

        seq += 1;

        tx.execute(
            "INSERT INTO journal (seq, generation, conversation_id, command_id, type, envelope)
             VALUES (?1, 1, ?2, ?3, 'command.accepted', '{}')",
            params![seq, conversation, command],
        )
        .unwrap();

        tx.execute(
            "INSERT INTO receipts VALUES (?1, ?2, 'queue_next', 'f', ?3, NULL, NULL, ?4, ?5, ?5,
                 '2026-10-24T00:00:00Z', 'fake', 'default', '/tmp')",
            params![command, conversation, user_text, turn as i64 + 1, seq],
        )
        .unwrap();

        tx.execute(
            "INSERT INTO command_states (command_id, conversation_id, queue_position, status)
             VALUES (?1, ?2, ?3, 'completed')",
            params![command, conversation, turn as i64 + 1],
        )
        .unwrap();

        tx.execute(
            "INSERT INTO blocks (conversation_id, ordinal, block_id, command_id, kind, text)
             VALUES (?1, ?2, ?3, ?4, 'user_text', ?5)",
            params![
                conversation,
                ordinal,
                format!("cmd:{command}"),
                command,
                user_text
            ],
        )
        .unwrap();

        tx.execute(
            "INSERT INTO blocks (conversation_id, ordinal, block_id, command_id, kind, text)
             VALUES (?1, ?2, ?3, ?4, 'assistant_text', ?5)",
            params![
                conversation,
                ordinal + 1,
                format!("txt:{command}:0"),
                command,
                reply_text
            ],
        )
        .unwrap();
    }

    tx.execute(
        "UPDATE conversations SET next_ordinal = ?2, next_queue_position = ?3 WHERE conversation_id = ?1",
        params![conversation, MESSAGES as i64 + 1, (MESSAGES / 2) as i64 + 1],
    )
    .unwrap();

    tx.commit().unwrap();
}

pub fn p95(mut samples: Vec<Duration>) -> Duration {
    samples.sort();

    samples[(samples.len() * 95).div_ceil(100) - 1]
}
