use markhor_contract::ids::Seq;
use rusqlite::{Connection, params};

use crate::journal::append::{to_i64, to_u64};
use crate::op_error::OpError;

pub struct StoredEvent {
    pub seq: Seq,
    pub envelope: String,
}

pub fn journal_head(conn: &Connection) -> Result<Seq, OpError> {
    let head: i64 = conn.query_row("SELECT COALESCE(MAX(seq), 0) FROM journal", [], |row| {
        row.get(0)
    })?;

    to_u64(head)
}

pub fn events_after(
    conn: &Connection,
    after: Seq,
    limit: u32,
) -> Result<Vec<StoredEvent>, OpError> {
    let mut statement = conn
        .prepare_cached("SELECT seq, envelope FROM journal WHERE seq > ?1 ORDER BY seq LIMIT ?2")?;

    let rows = statement.query_map(params![to_i64(after)?, limit], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;

    let mut events = Vec::new();

    for row in rows {
        let (seq, envelope) = row?;

        events.push(StoredEvent {
            seq: to_u64(seq)?,
            envelope,
        });
    }

    Ok(events)
}
