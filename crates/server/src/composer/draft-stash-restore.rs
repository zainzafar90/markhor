use markhor_contract::ids::StashId;
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::gone;
use crate::op_error::OpError;

pub fn take_stash(
    conn: &Connection,
    stash_id: StashId,
    request_id: Uuid,
) -> Result<String, OpError> {
    let stash_id = stash_id.to_string();
    let request_id = request_id.to_string();
    let receipt: Option<(String, String)> = conn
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

        return Ok(text);
    }

    /* delete and return: one device wins */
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
    let stash_id = stash_id.to_string();
    let acknowledged = conn.execute(
        "DELETE FROM draft_stash_restores WHERE stash_id = ?1 AND request_id = ?2",
        params![stash_id, request_id.to_string()],
    )?;

    if acknowledged == 0 && still_held(conn, &stash_id)? {
        return Err(gone());
    }

    Ok(())
}

/* no row left means an earlier ack won */
fn still_held(conn: &Connection, stash_id: &str) -> Result<bool, OpError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM draft_stash_restores WHERE stash_id = ?1)
             OR EXISTS (SELECT 1 FROM draft_stash WHERE stash_id = ?1)",
        [stash_id],
        |row| row.get(0),
    )?)
}
