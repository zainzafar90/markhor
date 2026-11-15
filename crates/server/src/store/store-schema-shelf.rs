use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_checkpoint_names::add_missing_column;

pub const V_SHELF: i64 = 78;

/* null setting: nobody saved one yet */
pub fn add_shelf(conn: &Connection) -> Result<(), OpError> {
    add_missing_column(
        conn,
        "server_settings",
        "shelf_after",
        "TEXT CHECK (shelf_after IN ('1', '3', '7', '14', 'never'))",
    )?;
    add_missing_column(
        conn,
        "server_settings",
        "shelf_keep_open_prs",
        "INTEGER CHECK (shelf_keep_open_prs IN (0, 1))",
    )?;
    add_missing_column(
        conn,
        "conversations",
        "keep_on_deck",
        "INTEGER NOT NULL DEFAULT 0 CHECK (keep_on_deck IN (0, 1))",
    )
}
