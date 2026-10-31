use markhor_contract::ids::ConversationId;
use rusqlite::Connection;
use uuid::Uuid;

use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::timeline::turn_cache::TurnChange;

/* temp triggers see every write path on the writer connection and roll back with it */
const TRIGGERS_DDL: &str = "
CREATE TEMP TABLE turn_changes (
    id INTEGER PRIMARY KEY,
    chat TEXT NOT NULL,
    change TEXT NOT NULL,
    ordinal INTEGER
);
CREATE TEMP TRIGGER turn_appended AFTER INSERT ON main.blocks
WHEN NEW.kind = 'user_text'
BEGIN INSERT INTO turn_changes (chat, change, ordinal) VALUES (NEW.conversation_id, 'appended', NEW.ordinal); END;
CREATE TEMP TRIGGER turn_moved AFTER UPDATE OF conversation_id, ordinal, kind, rewind_id ON main.blocks
WHEN OLD.kind = 'user_text' OR NEW.kind = 'user_text'
BEGIN INSERT INTO turn_changes (chat, change) VALUES (OLD.conversation_id, 'dropped'),
    (NEW.conversation_id, 'dropped'); END;
CREATE TEMP TRIGGER turn_removed AFTER DELETE ON main.blocks
WHEN OLD.kind = 'user_text'
BEGIN INSERT INTO turn_changes (chat, change) VALUES (OLD.conversation_id, 'dropped'); END;
CREATE TEMP TRIGGER turn_marked AFTER INSERT ON main.message_bookmarks
BEGIN INSERT INTO turn_changes (chat, change, ordinal) VALUES (NEW.conversation_id, 'marked',
    (SELECT ordinal FROM main.blocks WHERE block_id = NEW.block_id)); END;
CREATE TEMP TRIGGER turn_unmarked AFTER DELETE ON main.message_bookmarks
BEGIN INSERT INTO turn_changes (chat, change, ordinal) VALUES (OLD.conversation_id, 'unmarked',
    (SELECT ordinal FROM main.blocks WHERE block_id = OLD.block_id)); END;
CREATE TEMP TRIGGER turn_archived AFTER UPDATE OF archived_at ON main.conversations
BEGIN INSERT INTO turn_changes (chat, change) VALUES (NEW.conversation_id, 'dropped'); END;
CREATE TEMP TRIGGER turn_deleted AFTER DELETE ON main.conversations
BEGIN INSERT INTO turn_changes (chat, change) VALUES (OLD.conversation_id, 'dropped'); END;
";

const TAKE_SQL: &str = "SELECT chat, change, ordinal FROM temp.turn_changes ORDER BY id";

/* writer connection only; readers never write */
pub fn watch_turns(writer: &Connection) -> Result<(), OpError> {
    writer.execute_batch(TRIGGERS_DDL)?;

    Ok(())
}

/* inside the transaction: the rows vanish if it rolls back */
pub fn take_turn_changes(conn: &Connection) -> Result<Vec<TurnChange>, OpError> {
    let mut statement = conn.prepare_cached(TAKE_SQL)?;

    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<i64>>(2)?,
        ))
    })?;

    let mut changes = Vec::new();

    for row in rows {
        let (chat, change, ordinal) = row?;
        let next = parse_change(&chat, &change, ordinal)?;

        if changes.last() != Some(&next) {
            changes.push(next);
        }
    }

    if !changes.is_empty() {
        conn.execute("DELETE FROM temp.turn_changes", [])?;
    }

    Ok(changes)
}

/* a mark whose block has no ordinal cannot be patched in */
fn parse_change(chat: &str, change: &str, ordinal: Option<i64>) -> Result<TurnChange, OpError> {
    let chat = Uuid::parse_str(chat)
        .map(ConversationId)
        .map_err(|_| OpError::Persistence(format!("turn change for bad chat id {chat}")))?;

    let ordinal = ordinal.map(to_u64).transpose()?;

    match (change, ordinal) {
        ("appended", Some(ordinal)) => Ok(TurnChange::Appended(chat, ordinal)),
        ("marked", Some(ordinal)) => Ok(TurnChange::Bookmarked(chat, ordinal, true)),
        ("unmarked", Some(ordinal)) => Ok(TurnChange::Bookmarked(chat, ordinal, false)),
        ("dropped" | "marked" | "unmarked", _) => Ok(TurnChange::Dropped(chat)),
        _ => Err(OpError::Persistence(format!(
            "unknown turn change {change}"
        ))),
    }
}

#[cfg(test)]
#[path = "timeline-turn-changes-tests.rs"]
mod tests;
