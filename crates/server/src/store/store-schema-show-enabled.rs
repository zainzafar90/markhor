use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

pub const V_SHOW_ENABLED: i64 = 72;
/* on until a person turns it off */
pub const V_SHOW_DEFAULT_ON: i64 = 74;

pub fn add_show_enabled(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(
        conn,
        "project_agent_tools",
        "show_enabled",
        "INTEGER NOT NULL DEFAULT 1 CHECK (show_enabled IN (0, 1))",
    )
}

/* sqlite cannot change a default: rebuild the column, every row on */
pub fn turn_show_default_on(conn: &Connection) -> Result<(), OpError> {
    conn.execute_batch("ALTER TABLE project_agent_tools DROP COLUMN show_enabled")?;

    add_show_enabled(conn)
}
