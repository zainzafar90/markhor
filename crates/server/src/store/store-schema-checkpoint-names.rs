use rusqlite::Connection;

use crate::op_error::OpError;

pub const V_NAME_BYTES: i64 = 54;

/* exact bytes only for names that are not utf-8; safe twice */
const COLUMNS: [(&str, &str); 3] = [
    ("checkpoint_files", "path_bytes"),
    ("checkpoint_files", "from_path_bytes"),
    ("checkpoint_restore_paths", "path_bytes"),
];

pub fn add_name_bytes(conn: &Connection) -> Result<(), OpError> {
    for (table, column) in COLUMNS {
        let has_column: bool = conn.query_row(
            "SELECT COUNT(*) > 0 FROM pragma_table_info(?1) WHERE name = ?2",
            [table, column],
            |row| row.get(0),
        )?;

        if !has_column {
            conn.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {column} BLOB;"))?;
        }
    }

    Ok(())
}
