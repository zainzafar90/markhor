use std::path::Path;

use markhor_adapter_fake::markdown_document;
use rusqlite::{Connection, Transaction, params};

#[derive(Clone, Copy)]
pub enum ReplySize {
    Real,
    Lean,
}

pub struct Turn<'a> {
    pub conversation: &'a str,
    pub index: usize,
    pub seq: i64,
}

fn user_text(index: usize) -> String {
    format!(
        "Turn {index}: please refactor the `queue` module and explain each step.\n\n\
         ```ts\nconst pending = queue.filter((item) => item.state === \"pending\");\n```"
    )
}

/* lean fits 10k blocks in 5 MiB */
fn lean_reply(index: usize) -> String {
    format!(
        "Done with turn {index}.\n\n- the filter skips settled items\n- the `queue` module is split in two\n\n```ts\nqueue.drain();\n```"
    )
}

/* 1.5 to 4 KB, like a real reply */
fn real_reply(conversation: &str, index: usize) -> String {
    let seed = conversation.bytes().fold(index as u64, |hash, byte| {
        hash.wrapping_mul(31).wrapping_add(u64::from(byte))
    });

    markdown_document(seed, 1_500 + (index * 7_919) % 2_500)
}

fn reply_text(conversation: &str, index: usize, size: ReplySize) -> String {
    match size {
        ReplySize::Real => real_reply(conversation, index),
        ReplySize::Lean => lean_reply(index),
    }
}

fn insert_block(
    tx: &Transaction<'_>,
    turn: &Turn<'_>,
    ordinal: i64,
    command: &str,
    [block_id, kind, text]: [&str; 3],
) -> rusqlite::Result<usize> {
    tx.execute(
        "INSERT INTO blocks (conversation_id, ordinal, block_id, command_id, kind, text)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![turn.conversation, ordinal, block_id, command, kind, text],
    )
}

/* mirrors tests/support/test-seed.rs: one accepted, completed turn */
fn insert_turn(
    tx: &Transaction<'_>,
    turn: &Turn<'_>,
    reply: Option<ReplySize>,
    rewindable: bool,
) -> rusqlite::Result<()> {
    let command = uuid::Uuid::now_v7().to_string();
    let position = turn.index as i64 + 1;
    let ordinal = turn.index as i64 * 2 + 1;
    let text = user_text(turn.index);

    tx.execute(
        "INSERT INTO journal (seq, generation, conversation_id, command_id, type, envelope)
         VALUES (?1, 1, ?2, ?3, 'command.accepted', '{}')",
        params![turn.seq, turn.conversation, command],
    )?;
    tx.execute(
        "INSERT INTO receipts VALUES (?1, ?2, 'queue_next', 'f', ?3, NULL, NULL, ?4, ?5, ?5,
             '2026-10-24T00:00:00Z', 'fake', 'default', '/tmp')",
        params![command, turn.conversation, text, position, turn.seq],
    )?;
    let run = rewindable.then(|| uuid::Uuid::now_v7().to_string());

    tx.execute(
        "INSERT INTO command_states (command_id, conversation_id, queue_position, status, run_id)
         VALUES (?1, ?2, ?3, 'completed', ?4)",
        params![command, turn.conversation, position, run],
    )?;

    if let Some(run) = &run {
        /* rewind reads each turn's agent from dispatch */
        tx.execute(
            "INSERT INTO run_dispatches (run_id, command_id, native_session_id, resume,
                 dispatched_at)
             VALUES (?1, ?2, ?3, 0, '2026-10-24T00:00:00Z')",
            params![run, command, uuid::Uuid::now_v7().to_string()],
        )?;
    }

    insert_block(
        tx,
        turn,
        ordinal,
        &command,
        [&format!("cmd:{command}"), "user_text", &text],
    )?;

    if let Some(size) = reply {
        let block_id = format!("txt:{command}:0");
        let reply = reply_text(turn.conversation, turn.index, size);

        insert_block(
            tx,
            turn,
            ordinal + 1,
            &command,
            [&block_id, "assistant_text", &reply],
        )?;
    }

    Ok(())
}

/* appends `messages` blocks after the journal head */
pub fn seed_conversation(
    db: &Path,
    conversation: &str,
    messages: usize,
    rewindable: bool,
    size: ReplySize,
) -> Result<(), String> {
    let context = |error: rusqlite::Error| format!("seeding {conversation}: {error}");
    let mut conn = Connection::open(db).map_err(context)?;
    let tx = conn.transaction().map_err(context)?;
    let head: i64 = tx
        .query_row("SELECT MAX(seq) FROM journal", [], |row| row.get(0))
        .map_err(context)?;
    let turns = messages.div_ceil(2);

    for index in 0..turns {
        let turn = Turn {
            conversation,
            index,
            seq: head + 1 + index as i64,
        };

        insert_turn(
            &tx,
            &turn,
            (index * 2 + 1 < messages).then_some(size),
            rewindable,
        )
        .map_err(context)?;
    }

    tx.execute(
        "UPDATE conversations SET next_ordinal = ?2, next_queue_position = ?3,
             resume_session_id = ?4
         WHERE conversation_id = ?1",
        params![
            conversation,
            messages as i64 + 1,
            turns as i64 + 1,
            rewindable.then(|| uuid::Uuid::now_v7().to_string())
        ],
    )
    .map_err(context)?;
    markhor_server::fill_chat_marks(&tx, conversation)
        .map_err(|error| format!("seeding {conversation}: {error}"))?;
    tx.commit().map_err(context)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lean_reply_is_a_fraction_of_a_real_one() {
        let lean = reply_text("c", 3, ReplySize::Lean).len();
        let real = reply_text("c", 3, ReplySize::Real).len();

        assert!(lean * 3 < real, "lean {lean} vs real {real}");
        assert!(lean <= 200, "lean reply is {lean} bytes");
    }
}
