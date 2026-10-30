use markhor_contract::ids::TransferId;
use markhor_contract::transfer_manifest::MovedBlock;
use rusqlite::{Connection, params};

use crate::journal::append::{to_i64, to_u64};
use crate::op_error::OpError;

/* a resent page overwrites its own positions */
pub fn stage_rows(
    conn: &Connection,
    transfer: TransferId,
    first: u64,
    blocks: &[MovedBlock],
) -> Result<(), OpError> {
    let mut statement = conn.prepare_cached(
        "INSERT OR REPLACE INTO transfer_inbox_blocks (transfer_id, position, block)
         VALUES (?1, ?2, ?3)",
    )?;

    for (offset, block) in blocks.iter().enumerate() {
        statement.execute(params![
            transfer.to_string(),
            to_i64(first + offset as u64)?,
            serde_json::to_string(block)?
        ])?;
    }

    Ok(())
}

pub fn staged_count(conn: &Connection, transfer: TransferId) -> Result<u64, OpError> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM transfer_inbox_blocks WHERE transfer_id = ?1",
        params![transfer.to_string()],
        |row| row.get(0),
    )?;

    to_u64(count)
}

/* positions after `after`, in order, at most `limit` */
pub fn staged_page(
    conn: &Connection,
    transfer: TransferId,
    after: u64,
    limit: u64,
) -> Result<Vec<(u64, MovedBlock)>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT position, block FROM transfer_inbox_blocks
         WHERE transfer_id = ?1 AND position > ?2 ORDER BY position LIMIT ?3",
    )?;
    let rows = statement.query_map(
        params![transfer.to_string(), to_i64(after)?, to_i64(limit)?],
        |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
    )?;
    let mut page = Vec::new();

    for row in rows {
        let (position, json) = row?;

        page.push((to_u64(position)?, serde_json::from_str(&json)?));
    }

    Ok(page)
}

pub fn clear_rows(conn: &Connection, transfer: TransferId) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM transfer_inbox_blocks WHERE transfer_id = ?1",
        params![transfer.to_string()],
    )?;

    Ok(())
}
