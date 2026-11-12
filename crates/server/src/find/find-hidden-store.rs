use std::time::{Duration, Instant};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::find::hidden_marks::hidden_marks;
use crate::op_error::OpError;

/* a missing row counts as NULL marks */
const CHAT_PENDING_SQL: &str = "SELECT b.rowid, COALESCE(b.text, '') FROM blocks b
    LEFT JOIN block_hidden h ON h.rowid = b.rowid
    WHERE b.conversation_id = ?1 AND b.kind = 'assistant_text' AND h.marks IS NULL";

/* the next rowid to read, inclusive */
const CURSOR_SQL: &str = "SELECT after FROM block_hidden_fill";

/* text is read for replies only */
const NEXT_SQL: &str = "SELECT rowid, kind = 'assistant_text',
        CASE kind WHEN 'assistant_text' THEN COALESCE(text, '') END
    FROM blocks WHERE rowid >= ?1 ORDER BY rowid LIMIT ?2";

const PUT_SQL: &str = "INSERT OR REPLACE INTO block_hidden (rowid, marks) VALUES (?1, ?2)";

/* keeps each write transaction short */
const BATCH_ROWS: i64 = 512;

/* the reply's write path calls this */
pub fn store_marks(conn: &Connection, rowid: i64, text: &str) -> Result<(), OpError> {
    conn.prepare_cached(PUT_SQL)?
        .execute(params![rowid, hidden_marks(text)])?;

    Ok(())
}

/* bulk copies land NULL; fill them in place */
pub fn fill_chat_marks(conn: &Connection, chat: &str) -> Result<(), OpError> {
    let mut pending = conn.prepare_cached(CHAT_PENDING_SQL)?;
    let mut rows = pending.query(params![chat])?;
    let mut found = Vec::new();

    while let Some(row) = rows.next()? {
        let text: String = row.get(1)?;

        found.push((row.get::<_, i64>(0)?, hidden_marks(&text)));
    }

    let mut set = conn.prepare_cached(PUT_SQL)?;

    for (rowid, marks) in found {
        set.execute(params![rowid, marks])?;
    }

    Ok(())
}

/* None: the fill is done */
fn fill_batch(conn: &Connection, deadline: Option<Instant>) -> Result<Option<usize>, OpError> {
    let Some(from) = conn
        .query_row(CURSOR_SQL, [], |row| row.get::<_, i64>(0))
        .optional()?
    else {
        return Ok(None);
    };
    let mut next = conn.prepare_cached(NEXT_SQL)?;
    let mut rows = next.query(params![from, BATCH_ROWS])?;
    let mut put = conn.prepare_cached(PUT_SQL)?;
    let (mut last, mut filled) = (None, 0);

    while let Some(row) = rows.next()? {
        let rowid: i64 = row.get(0)?;

        last = Some(rowid);

        if row.get(1)? {
            let text: String = row.get(2)?;

            put.execute(params![rowid, hidden_marks(&text)])?;
            filled += 1;
        }

        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            break;
        }
    }

    match last.and_then(|last| last.checked_add(1)) {
        Some(next) => conn.execute("UPDATE block_hidden_fill SET after = ?1", [next])?,
        None => conn.execute("DELETE FROM block_hidden_fill", [])?,
    };

    Ok(Some(filled))
}

/* one row at least; the next open resumes */
pub fn fill_pending_marks(conn: &mut Connection, budget: Duration) -> Result<usize, OpError> {
    let started = Instant::now();
    let deadline = started.checked_add(budget);
    let mut filled = 0;

    loop {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let batch = fill_batch(&tx, deadline)?;

        tx.commit()?;

        match batch {
            Some(count) => filled += count,
            None => return Ok(filled),
        }

        if started.elapsed() >= budget {
            return Ok(filled);
        }
    }
}

#[cfg(test)]
#[path = "find-hidden-store-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "find-hidden-fill-tests.rs"]
mod fill_tests;
