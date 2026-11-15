use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

pub const V_IDLE_COMPACTION: i64 = 77;

/* the setting, and one send's choice to skip it */
pub fn add_idle_compaction(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(
        conn,
        "server_settings",
        "idle_compaction",
        "TEXT NOT NULL DEFAULT 'on_return' CHECK (idle_compaction IN ('on_return', 'never'))",
    )?;
    add_missing_column(
        conn,
        "receipts",
        "skip_idle_compaction",
        "INTEGER NOT NULL DEFAULT 0",
    )
}
