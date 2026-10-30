use markhor_contract::draft_stash::{SaveStash, StashSummary};
use markhor_contract::ids::StashId;
use markhor_contract::reply::ErrorCode;
use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use crate::journal::append::now;
use crate::op_error::OpError;

#[path = "draft-stash-restore.rs"]
mod restore;

pub use restore::{acknowledge_stash, take_stash};

pub const STASH_LIMIT: u32 = 20;
pub const MAX_STASH_BYTES: usize = 1024 * 1024;

/* SQLite substr counts characters, not bytes */
const SUMMARY: &str = "SELECT stash_id, substr(text, 1, 200), length(CAST(text AS BLOB)), saved_at
     FROM draft_stash";

#[derive(Debug, PartialEq, Eq)]
pub struct Saved {
    pub entry: StashSummary,
    pub dropped: Option<StashSummary>,
}

/* refused whole, never cut */
pub fn valid_stash_text(text: &str) -> Result<(), OpError> {
    if text.trim().is_empty() {
        return Err(OpError::invalid("an empty draft cannot be stashed"));
    }

    if text.contains('\0') {
        return Err(OpError::invalid("a draft cannot contain NUL characters"));
    }

    if text.len() > MAX_STASH_BYTES {
        return Err(OpError::invalid(format!(
            "this draft is {} KiB; a stashed draft can be at most 1024 KiB",
            text.len().div_ceil(1024)
        )));
    }

    Ok(())
}

fn summary(row: &Row<'_>) -> rusqlite::Result<(String, String, i64, String)> {
    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
}

fn parsed(
    (id, preview, bytes, saved_at): (String, String, i64, String),
) -> Result<StashSummary, OpError> {
    let stash_id = Uuid::parse_str(&id)
        .map_err(|_| OpError::Persistence(format!("stored stash id {id} is not a uuid")))?;

    Ok(StashSummary {
        stash_id: StashId(stash_id),
        preview,
        bytes: u64::try_from(bytes)
            .map_err(|_| OpError::Persistence(format!("stash {id} has a negative size")))?,
        saved_at,
    })
}

fn query(conn: &Connection, tail: &str, id: Option<&str>) -> Result<Vec<StashSummary>, OpError> {
    let mut statement = conn.prepare(&format!("{SUMMARY} {tail}"))?;
    let rows = match id {
        Some(id) => statement
            .query_map([id], summary)?
            .collect::<Result<Vec<_>, _>>()?,
        None => statement
            .query_map([], summary)?
            .collect::<Result<Vec<_>, _>>()?,
    };

    rows.into_iter().map(parsed).collect()
}

/* newest first */
pub fn list_stash(conn: &Connection) -> Result<Vec<StashSummary>, OpError> {
    query(conn, "ORDER BY position DESC", None)
}

fn one(conn: &Connection, stash_id: &str) -> Result<StashSummary, OpError> {
    query(conn, "WHERE stash_id = ?1", Some(stash_id))?
        .pop()
        .ok_or_else(|| OpError::Persistence("a saved stash entry vanished".to_owned()))
}

/* a retry with the same id and text is a no-op */
pub fn save_stash(
    conn: &Connection,
    body: &SaveStash,
    expected_drop: Option<StashId>,
) -> Result<Saved, OpError> {
    valid_stash_text(&body.text)?;

    let stash_id = body.stash_id.to_string();
    let stored: Option<String> = conn
        .query_row(
            "SELECT text FROM draft_stash WHERE stash_id = ?1",
            [&stash_id],
            |row| row.get(0),
        )
        .optional()?;

    if let Some(stored) = stored {
        if stored != body.text {
            return Err(OpError::invalid(
                "this stash id was already saved with other text",
            ));
        }

        return Ok(Saved {
            entry: one(conn, &stash_id)?,
            dropped: None,
        });
    }

    let entries = list_stash(conn)?;
    let dropping = if entries.len()
        >= usize::try_from(STASH_LIMIT).map_err(|error| OpError::Persistence(error.to_string()))?
    {
        entries.last().map(|entry| entry.stash_id)
    } else {
        None
    };

    if dropping != expected_drop {
        return Err(OpError::rejected(
            ErrorCode::SettingsConflict,
            "the stash changed; review the draft to drop before saving again",
        ));
    }

    conn.execute(
        "INSERT INTO draft_stash (stash_id, text, saved_at) VALUES (?1, ?2, ?3)",
        params![stash_id, body.text, now(conn)?],
    )?;

    let beyond = query(
        conn,
        &format!("ORDER BY position DESC LIMIT -1 OFFSET {STASH_LIMIT}"),
        None,
    )?;

    for old in &beyond {
        conn.execute(
            "DELETE FROM draft_stash WHERE stash_id = ?1",
            [old.stash_id.to_string()],
        )?;
    }

    Ok(Saved {
        entry: one(conn, &stash_id)?,
        dropped: beyond.into_iter().next(),
    })
}

fn gone() -> OpError {
    OpError::not_found("that draft was already restored or removed")
}

pub fn remove_stash(conn: &Connection, stash_id: StashId) -> Result<(), OpError> {
    let removed = conn.execute(
        "DELETE FROM draft_stash WHERE stash_id = ?1",
        [stash_id.to_string()],
    )?;

    match removed {
        0 => Err(gone()),
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "draft-stash-tests.rs"]
mod tests;
