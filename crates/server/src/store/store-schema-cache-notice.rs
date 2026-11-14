use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

pub const V_CACHE_NOTICE: i64 = 76;

/* last model activity and the context size then; null: unknown */
pub fn add_cache_notice_columns(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(conn, "conversations", "last_model_at", "TEXT")?;
    add_missing_column(conn, "conversations", "context_tokens", "INTEGER")
}
