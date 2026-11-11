use rusqlite::Connection;

use crate::op_error::OpError;

/* empty account id is Default */
pub const V_AGENT_LIMITS: i64 = 69;

const AGENT_LIMITS_DDL: &str = "
CREATE TABLE IF NOT EXISTS agent_limits (
    harness TEXT NOT NULL CHECK (harness <> ''),
    account_id TEXT NOT NULL DEFAULT '',
    limits TEXT NOT NULL,
    PRIMARY KEY (harness, account_id)
);
";

const COPY_USAGE: &str = "
INSERT OR IGNORE INTO agent_limits (harness, account_id, limits)
SELECT harness, '', limits FROM usage_limits;
DROP TABLE usage_limits;
";

const COPY_ACCOUNTS: &str = "
INSERT OR IGNORE INTO agent_limits (harness, account_id, limits)
SELECT a.harness, l.account_id, l.limits
FROM account_limits l JOIN accounts a ON a.account_id = l.account_id;
DROP TABLE account_limits;
";

/* safe twice; old tables copied once */
pub fn add_agent_limits(conn: &Connection) -> Result<(), OpError> {
    conn.execute_batch(AGENT_LIMITS_DDL)?;

    if table_exists(conn, "usage_limits")? {
        conn.execute_batch(COPY_USAGE)?;
    }

    if table_exists(conn, "account_limits")? {
        conn.execute_batch(COPY_ACCOUNTS)?;
    }

    Ok(())
}

fn table_exists(conn: &Connection, name: &str) -> Result<bool, OpError> {
    Ok(conn.query_row(
        "SELECT COUNT(*) > 0 FROM sqlite_schema WHERE type = 'table' AND name = ?1",
        [name],
        |row| row.get(0),
    )?)
}
