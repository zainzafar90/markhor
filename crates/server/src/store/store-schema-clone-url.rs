use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

/* null: not cloned, or rebuilt from the journal */
pub const V_CLONE_URL: i64 = 71;

pub fn add_clone_url(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(conn, "projects", "clone_url", "TEXT")
}
