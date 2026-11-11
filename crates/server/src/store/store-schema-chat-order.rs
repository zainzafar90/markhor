use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

/* per chat; null keeps today's order */
pub const V_CHAT_ORDER: i64 = 68;

pub fn add_chat_order(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(
        conn,
        "conversations",
        "sort_order",
        "INTEGER CHECK (sort_order IS NULL OR sort_order >= 0)",
    )
}
