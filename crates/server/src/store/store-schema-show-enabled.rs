use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

/* off until a person turns show and suggest on */
pub const V_SHOW_ENABLED: i64 = 72;

pub fn add_show_enabled(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(
        conn,
        "project_agent_tools",
        "show_enabled",
        "INTEGER NOT NULL DEFAULT 0 CHECK (show_enabled IN (0, 1))",
    )
}
