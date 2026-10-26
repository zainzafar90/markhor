use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::harness::Harness;
use zenro_contract::ids::AccountId;
use zenro_contract::reply::ErrorCode;

use crate::command::receipt::{parse_harness, parse_uuid};
use crate::journal::append::to_u64;
use crate::op_error::OpError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountRow {
    pub account_id: AccountId,
    pub harness: Harness,
    pub label: String,
    pub folder: String,
    pub created_at: String,
}

const COLUMNS: &str = "account_id, harness, label, folder, created_at";

type Raw = (String, String, String, String, String);

fn read_raw(row: &rusqlite::Row<'_>) -> rusqlite::Result<Raw> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
    ))
}

fn into_row((id, harness, label, folder, created_at): Raw) -> Result<AccountRow, OpError> {
    Ok(AccountRow {
        account_id: AccountId(parse_uuid(&id)?),
        harness: parse_harness(&harness)?,
        label,
        folder,
        created_at,
    })
}

/* the Default account is none or the empty string */
pub fn stored_account(stored: Option<String>) -> Result<Option<AccountId>, OpError> {
    match stored.as_deref() {
        None | Some("") => Ok(None),
        Some(text) => Ok(Some(AccountId(parse_uuid(text)?))),
    }
}

/* removed accounts still resolve: their chats keep running */
pub fn find(conn: &Connection, id: AccountId) -> Result<Option<AccountRow>, OpError> {
    let raw = conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM accounts WHERE account_id = ?1"),
            params![id.to_string()],
            read_raw,
        )
        .optional()?;

    raw.map(into_row).transpose()
}

pub fn require_active(conn: &Connection, id: AccountId) -> Result<AccountRow, OpError> {
    let raw = conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM accounts WHERE account_id = ?1 AND removed_at IS NULL"),
            params![id.to_string()],
            read_raw,
        )
        .optional()?;

    raw.map(into_row)
        .transpose()?
        .ok_or_else(|| OpError::not_found("no such account"))
}

pub fn list_active(conn: &Connection) -> Result<Vec<AccountRow>, OpError> {
    let mut statement = conn.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM accounts WHERE removed_at IS NULL ORDER BY created_at, account_id"
    ))?;
    let rows = statement.query_map([], read_raw)?;

    rows.map(|raw| into_row(raw?)).collect()
}

fn exists_error(label: &str) -> OpError {
    OpError::rejected(
        ErrorCode::AccountExists,
        format!("An account named {label} already exists for this agent"),
    )
}

pub fn insert(conn: &Connection, row: &AccountRow) -> Result<(), OpError> {
    let inserted = conn.execute(
        "INSERT INTO accounts (account_id, harness, label, folder, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            row.account_id.to_string(),
            row.harness.as_str(),
            row.label,
            row.folder,
            row.created_at
        ],
    );

    match inserted {
        Err(rusqlite::Error::SqliteFailure(error, _))
            if error.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            Err(exists_error(&row.label))
        }
        other => other.map(|_| ()).map_err(OpError::from),
    }
}

/* the label of an active account that already uses this folder */
pub fn folder_taken(conn: &Connection, folder: &str) -> Result<Option<String>, OpError> {
    Ok(conn
        .query_row(
            "SELECT label FROM accounts WHERE folder = ?1 AND removed_at IS NULL",
            params![folder],
            |row| row.get(0),
        )
        .optional()?)
}

/* an add whose folder failed: nothing else can reference it yet */
pub fn delete_new(conn: &Connection, id: AccountId) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM accounts WHERE account_id = ?1",
        params![id.to_string()],
    )?;

    Ok(())
}

pub fn rename(conn: &Connection, id: AccountId, label: &str) -> Result<(), OpError> {
    let renamed = conn.execute(
        "UPDATE accounts SET label = ?2 WHERE account_id = ?1 AND removed_at IS NULL",
        params![id.to_string(), label],
    );

    match renamed {
        Ok(1) => Ok(()),
        Ok(_) => Err(OpError::not_found("no such account")),
        Err(rusqlite::Error::SqliteFailure(error, _))
            if error.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            Err(exists_error(label))
        }
        Err(error) => Err(error.into()),
    }
}

pub fn all_ids(conn: &Connection) -> Result<Vec<AccountId>, OpError> {
    let mut statement = conn.prepare_cached("SELECT account_id FROM accounts")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;

    rows.map(|text| Ok(AccountId(parse_uuid(&text?)?)))
        .collect()
}

/* not-archived chats per account; the Default account has no row */
pub fn chat_counts(conn: &Connection) -> Result<HashMap<AccountId, u64>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT account_id, COUNT(*) FROM conversations
         WHERE archived_at IS NULL AND account_id IS NOT NULL AND account_id <> ''
         GROUP BY account_id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;

    rows.map(|raw| {
        let (id, count) = raw?;

        Ok((AccountId(parse_uuid(&id)?), to_u64(count)?))
    })
    .collect()
}

/* chats that are not archived */
pub fn chats_using(conn: &Connection, id: AccountId) -> Result<u64, OpError> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM conversations WHERE account_id = ?1 AND archived_at IS NULL",
        params![id.to_string()],
        |row| row.get(0),
    )?;

    to_u64(count)
}

pub fn mark_removed(conn: &Connection, id: AccountId, at: &str) -> Result<(), OpError> {
    conn.execute(
        "UPDATE accounts SET removed_at = ?2 WHERE account_id = ?1 AND removed_at IS NULL",
        params![id.to_string(), at],
    )?;

    Ok(())
}
