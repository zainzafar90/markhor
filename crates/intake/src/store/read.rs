//! Row decoding shared by the accept path and read endpoints.

use rusqlite::{Connection, OptionalExtension, Row};

use crate::model::{IntakeError, Receipt, Snapshot};

const RECEIPT_COLUMNS: &str = "command_id, conversation_id, kind, fingerprint, origin_device,
    acceptance_state, queue_position, journal_generation, event_seq, resulting_revision,
    accepted_at, snap_harness, snap_model, snap_permission_policy_ref, snap_workspace,
    snap_settings_revision";

fn decode(r: &Row<'_>) -> rusqlite::Result<Receipt> {
    Ok(Receipt {
        command_id: r.get(0)?,
        conversation_id: r.get(1)?,
        kind: r.get(2)?,
        fingerprint: r.get(3)?,
        origin_device: r.get(4)?,
        acceptance_state: r.get(5)?,
        queue_position: r.get(6)?,
        journal_generation: r.get(7)?,
        event_seq: r.get(8)?,
        resulting_revision: r.get(9)?,
        accepted_at: r.get(10)?,
        snapshot: Snapshot {
            harness: r.get(11)?,
            model: r.get(12)?,
            permission_policy_ref: r.get(13)?,
            workspace: r.get(14)?,
            settings_revision: r.get(15)?,
        },
    })
}

pub fn receipt(conn: &Connection, command_id: &str) -> Result<Option<Receipt>, IntakeError> {
    let sql = format!("SELECT {RECEIPT_COLUMNS} FROM commands WHERE command_id = ?1");
    Ok(conn.query_row(&sql, [command_id], decode).optional()?)
}

pub fn receipts(conn: &Connection, conversation_id: &str) -> Result<Vec<Receipt>, IntakeError> {
    let sql = format!(
        "SELECT {RECEIPT_COLUMNS} FROM commands WHERE conversation_id = ?1 ORDER BY queue_position"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([conversation_id], decode)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn status(conn: &Connection, command_id: &str) -> Result<String, IntakeError> {
    Ok(conn.query_row(
        "SELECT status FROM queue_items WHERE command_id = ?1",
        [command_id],
        |r| r.get(0),
    )?)
}

pub fn revision(conn: &Connection, conversation_id: &str) -> Result<i64, IntakeError> {
    conn.query_row(
        "SELECT revision FROM conversations WHERE conversation_id = ?1",
        [conversation_id],
        |r| r.get(0),
    )
    .optional()?
    .ok_or(IntakeError::UnknownConversation)
}

pub fn environment_id(conn: &Connection) -> Result<String, IntakeError> {
    Ok(conn.query_row("SELECT environment_id FROM environment", [], |r| r.get(0))?)
}

pub fn generation(conn: &Connection) -> Result<i64, IntakeError> {
    Ok(
        conn.query_row("SELECT journal_generation FROM environment", [], |r| {
            r.get(0)
        })?,
    )
}
