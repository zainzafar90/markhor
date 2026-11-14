use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

pub const V_OWN_MCP: i64 = 75;

pub fn add_own_mcp_enabled(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(
        conn,
        "project_agent_tools",
        "own_mcp_enabled",
        "INTEGER NOT NULL DEFAULT 0 CHECK (own_mcp_enabled IN (0, 1))",
    )
}
