use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

/* per chat; off until the person opts in */
pub const V_AUTO_RESUME: i64 = 64;

pub fn add_auto_resume(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(
        conn,
        "conversations",
        "auto_resume",
        "INTEGER NOT NULL DEFAULT 0 CHECK (auto_resume IN (0, 1))",
    )
}
