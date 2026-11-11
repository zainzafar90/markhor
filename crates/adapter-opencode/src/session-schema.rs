use rusqlite::Connection;

pub const UNRECOGNISED: &str = "OpenCode history format not recognised";

/* the only tables and columns import ever reads */
const NEEDED: [(&str, &[&str]); 3] = [
    (
        "session",
        &["id", "parent_id", "directory", "title", "time_updated"],
    ),
    ("message", &["id", "session_id", "time_created", "data"]),
    (
        "part",
        &["id", "message_id", "session_id", "time_created", "data"],
    ),
];

fn columns(conn: &Connection, table: &str) -> rusqlite::Result<Vec<String>> {
    let mut statement = conn.prepare("SELECT name FROM pragma_table_info(?1)")?;
    let names = statement.query_map([table], |row| row.get(0))?;

    names.collect()
}

/* Ok(false) means the layout differs from what was expected */
pub fn is_recognised(conn: &Connection) -> rusqlite::Result<bool> {
    for (table, wanted) in NEEDED {
        let have = columns(conn, table)?;

        if !wanted.iter().all(|name| have.iter().any(|col| col == name)) {
            return Ok(false);
        }
    }

    Ok(true)
}
