use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;
use zenro_contract::ids::StashId;

use super::gone;
use crate::op_error::OpError;

/* Feature-local migration runs inside the writer transaction. */
fn ensure_receipts(conn: &Connection) -> Result<(), OpError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS draft_stash_restores (
            stash_id TEXT PRIMARY KEY,
            request_id TEXT NOT NULL UNIQUE,
            text TEXT
        );",
    )?;

    Ok(())
}

pub fn take_stash(
    conn: &Connection,
    stash_id: StashId,
    request_id: Uuid,
) -> Result<String, OpError> {
    ensure_receipts(conn)?;

    let stash_id = stash_id.to_string();
    let request_id = request_id.to_string();
    let receipt: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT stash_id, text FROM draft_stash_restores WHERE request_id = ?1",
            [&request_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    if let Some((claimed, text)) = receipt {
        if claimed != stash_id {
            return Err(OpError::invalid(
                "this restore request belongs to another draft",
            ));
        }

        return text.ok_or_else(gone);
    }

    let text: String = conn
        .query_row(
            "DELETE FROM draft_stash WHERE stash_id = ?1 RETURNING text",
            [&stash_id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(gone)?;

    conn.execute(
        "INSERT INTO draft_stash_restores (stash_id, request_id, text) VALUES (?1, ?2, ?3)",
        params![stash_id, request_id, text],
    )?;

    Ok(text)
}

pub fn acknowledge_stash(
    conn: &Connection,
    stash_id: StashId,
    request_id: Uuid,
) -> Result<(), OpError> {
    ensure_receipts(conn)?;

    let acknowledged = conn.execute(
        "UPDATE draft_stash_restores SET text = NULL WHERE stash_id = ?1 AND request_id = ?2",
        params![stash_id.to_string(), request_id.to_string()],
    )?;

    if acknowledged == 0 {
        return Err(gone());
    }

    Ok(())
}
