use markhor_contract::ids::TransferId;
use rusqlite::{Connection, OptionalExtension};

use crate::op_error::OpError;
use crate::transfer::endpoint::Endpoint;
use crate::transfer::step_error::StepError;

fn copy_allowed(conn: &Connection, id: TransferId) -> Result<(), OpError> {
    let releasing: Option<bool> = conn
        .query_row(
            "SELECT releasing FROM transfers WHERE transfer_id = ?1",
            [id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    if releasing == Some(false) {
        return Ok(());
    }

    Err(OpError::rejected(
        markhor_contract::reply::ErrorCode::MoveRefused,
        "the move was cancelled",
    ))
}

pub async fn require_copy(source: &Endpoint<'_>, id: TransferId) -> Result<(), StepError> {
    source
        .app()
        .store
        .read(move |conn| copy_allowed(conn, id))
        .await
        .map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::schema_transfer::TRANSFER_DDL;

    #[test]
    fn a_cancelled_or_missing_transfer_stops_copying_before_the_next_chunk() {
        let conn = Connection::open_in_memory().unwrap();
        let id = TransferId::new_v7();

        conn.execute_batch("CREATE TABLE conversations (conversation_id TEXT PRIMARY KEY);")
            .unwrap();
        conn.execute_batch(TRANSFER_DDL).unwrap();
        conn.execute(
            "INSERT INTO transfers (transfer_id, conversation_id, target_conversation_id,
            source, target, state, created_at, updated_at)
            VALUES (?1, 'c', 't', '{}', '{}', 'locked', 'now', 'now')",
            [id.to_string()],
        )
        .unwrap();

        assert!(copy_allowed(&conn, id).is_ok());

        conn.execute("UPDATE transfers SET releasing = 1", [])
            .unwrap();

        assert!(copy_allowed(&conn, id).is_err());
        assert!(copy_allowed(&conn, TransferId::new_v7()).is_err());
    }
}
