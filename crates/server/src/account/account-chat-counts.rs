use std::collections::HashMap;

use rusqlite::{Connection, params};
use zenro_contract::ids::AccountId;

use crate::command::receipt::parse_uuid;
use crate::journal::append::to_u64;
use crate::op_error::OpError;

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
