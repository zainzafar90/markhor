use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

/* JSON; null: every option at its default */
pub const V_AGENT_OPTIONS: i64 = 66;

pub fn add_agent_options(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(
        conn,
        "conversations",
        "agent_options",
        "TEXT CHECK (agent_options IS NULL OR json_valid(agent_options))",
    )
}
