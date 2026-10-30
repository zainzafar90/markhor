use markhor_contract::harness::Harness;
use rusqlite::{Connection, params};

use crate::command::active::active_statuses;
use crate::op_error::OpError;

pub fn chats_running(conn: &Connection, harness: Harness) -> Result<u32, OpError> {
    let count = conn.query_row(
        concat!(
            "SELECT COUNT(DISTINCT s.conversation_id) FROM command_states s
         JOIN conversations c ON c.conversation_id = s.conversation_id
         WHERE s.status IN ",
            active_statuses!(),
            " AND c.harness = ?1"
        ),
        params![harness.as_str()],
        |row| row.get(0),
    )?;

    Ok(count)
}

pub fn busy_message(name: &str, chats: u32) -> String {
    match chats {
        1 => format!("{name} is running in 1 chat. Update after it finishes."),
        _ => format!("{name} is running in {chats} chats. Update after they finish."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_refusal_counts_chats_in_plain_words() {
        assert_eq!(
            busy_message("Codex", 2),
            "Codex is running in 2 chats. Update after they finish."
        );
        assert_eq!(
            busy_message("Codex", 1),
            "Codex is running in 1 chat. Update after it finishes."
        );
    }
}
