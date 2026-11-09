use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

/* move's destination account; null: Default */
pub const V_TRANSFER_ACCOUNT: i64 = 62;

pub fn add_transfer_account(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(conn, "transfers", "target_account", "TEXT")
}
