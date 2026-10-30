use std::collections::HashMap;

use markhor_contract::ids::AccountId;
use rusqlite::{Connection, params};

use crate::command::receipt::parse_uuid;
use crate::journal::append::to_u64;
use crate::op_error::OpError;

/* each not-archived chat once per account it selects, holds a session for, or leaves */
const CHAT_ACCOUNTS: &str = "
    SELECT account_id AS account, conversation_id FROM conversations
        WHERE archived_at IS NULL
    UNION
    SELECT s.account_id, s.conversation_id FROM chat_sessions s
        JOIN conversations c ON c.conversation_id = s.conversation_id
        WHERE c.archived_at IS NULL
    UNION
    SELECT json_extract(pending_switch, '$.from.account'), conversation_id FROM conversations
        WHERE archived_at IS NULL";

/* not-archived chats per account; the Default account has no row */
pub fn chat_counts(conn: &Connection) -> Result<HashMap<AccountId, u64>, OpError> {
    let sql = format!(
        "SELECT account, COUNT(*) FROM ({CHAT_ACCOUNTS})
         WHERE account IS NOT NULL AND account <> '' GROUP BY account"
    );
    let mut statement = conn.prepare_cached(&sql)?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;

    rows.map(|raw| {
        let (id, count) = raw?;

        Ok((AccountId(parse_uuid(&id)?), to_u64(count)?))
    })
    .collect()
}

pub fn chats_using(conn: &Connection, id: AccountId) -> Result<u64, OpError> {
    let sql = format!("SELECT COUNT(*) FROM ({CHAT_ACCOUNTS}) WHERE account = ?1");
    let count: i64 = conn.query_row(&sql, params![id.to_string()], |row| row.get(0))?;

    to_u64(count)
}
