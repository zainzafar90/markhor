use std::str::FromStr;

use markhor_contract::command::{Receipt, SettingsSnapshot, SubmitCommand};
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId};
use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use crate::command::status::parse_kind;
use crate::journal::append::{to_i64, to_u64};
use crate::op_error::OpError;

const RECEIPT_COLUMNS: &str = "command_id, conversation_id, kind, fingerprint, queue_position, seq,
    revision, accepted_at, harness, snapshot_model, cwd";

pub fn find_receipt(conn: &Connection, command_id: CommandId) -> Result<Option<Receipt>, OpError> {
    let sql = format!("SELECT {RECEIPT_COLUMNS} FROM receipts WHERE command_id = ?1");

    let row = conn
        .query_row(&sql, params![command_id.to_string()], read_row)
        .optional()?;

    row.map(into_receipt).transpose()
}

/* receipts are immutable once inserted */
pub fn insert_receipt(
    conn: &Connection,
    receipt: &Receipt,
    body: &SubmitCommand,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO receipts (command_id, conversation_id, kind, fingerprint, text, model,
             expected_run_id, queue_position, seq, revision, accepted_at, harness, snapshot_model, cwd,
             skip_idle_compaction)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        params![
            receipt.command_id.to_string(),
            receipt.conversation_id.to_string(),
            receipt.kind.as_str(),
            receipt.fingerprint,
            body.text,
            body.settings.model,
            body.expected_run_id.map(|id| id.to_string()),
            to_i64(receipt.queue_position)?,
            to_i64(receipt.seq)?,
            to_i64(receipt.revision)?,
            receipt.accepted_at,
            receipt.settings_snapshot.harness.as_str(),
            receipt.settings_snapshot.model,
            receipt.settings_snapshot.cwd,
            body.skip_idle_compaction,
        ],
    )?;

    Ok(())
}

type ReceiptRow = (
    String,
    String,
    String,
    String,
    i64,
    i64,
    i64,
    String,
    String,
    String,
    String,
);

fn read_row(row: &Row<'_>) -> rusqlite::Result<ReceiptRow> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
        row.get(7)?,
        row.get(8)?,
        row.get(9)?,
        row.get(10)?,
    ))
}

fn into_receipt(row: ReceiptRow) -> Result<Receipt, OpError> {
    let (
        command_id,
        conversation_id,
        kind,
        fingerprint,
        position,
        seq,
        revision,
        at,
        harness,
        model,
        cwd,
    ) = row;

    Ok(Receipt {
        command_id: CommandId(parse_uuid(&command_id)?),
        conversation_id: ConversationId(parse_uuid(&conversation_id)?),
        kind: parse_kind(&kind)?,
        fingerprint,
        queue_position: to_u64(position)?,
        seq: to_u64(seq)?,
        revision: to_u64(revision)?,
        accepted_at: at,
        settings_snapshot: SettingsSnapshot {
            harness: parse_harness(&harness)?,
            model,
            cwd,
        },
    })
}

pub fn parse_harness(text: &str) -> Result<Harness, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("stored harness {text} is unknown")))
}

pub fn parse_uuid(text: &str) -> Result<Uuid, OpError> {
    Uuid::from_str(text)
        .map_err(|_| OpError::Persistence(format!("stored id {text} is not a uuid")))
}
