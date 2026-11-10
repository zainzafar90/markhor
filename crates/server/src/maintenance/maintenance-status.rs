use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::Serialize;

use crate::maintenance::listen::read_listen;
use crate::store::lock::server_owns;
use crate::store::open::{BUSY_TIMEOUT, DATABASE_FILE, inspect, read_only_flags};

/* never holds a token, link or secret */
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct StatusReport {
    pub running: bool,
    pub version: &'static str,
    pub data_dir: PathBuf,
    pub schema_version: Option<i64>,
    pub store_bytes: Option<u64>,
    pub chats: Option<i64>,
    pub active_runs: Option<i64>,
    pub listening: Option<String>,
}

pub fn store_bytes(data_dir: &Path) -> Result<u64, String> {
    let main = data_dir.join(DATABASE_FILE);
    let mut total = 0;

    for suffix in ["", "-wal"] {
        let mut name = main.as_os_str().to_owned();

        name.push(suffix);

        match fs::metadata(&name) {
            Ok(meta) => total += meta.len(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("cannot stat the store: {error}")),
        }
    }

    Ok(total)
}

pub fn active_runs(conn: &Connection) -> Result<i64, String> {
    conn.query_row(
        "SELECT COUNT(*) FROM command_states WHERE status IN ('dispatching', 'running')",
        [],
        |row| row.get(0),
    )
    .map_err(|error| format!("cannot count active runs: {error}"))
}

pub fn read_status(data_dir: &Path) -> Result<StatusReport, String> {
    /* only a server writes its address; offline jobs clear it */
    let listening = read_listen(data_dir);
    let running = server_owns(data_dir)? && listening.is_some();
    let mut report = StatusReport {
        running,
        version: env!("CARGO_PKG_VERSION"),
        data_dir: data_dir.to_path_buf(),
        schema_version: None,
        store_bytes: None,
        chats: None,
        active_runs: None,
        listening: listening.filter(|_| running),
    };
    let path = data_dir.join(DATABASE_FILE);

    if !path.is_file() {
        return Ok(report);
    }

    let conn = Connection::open_with_flags(&path, read_only_flags())
        .and_then(|conn| conn.busy_timeout(BUSY_TIMEOUT).map(|()| conn))
        .map_err(|error| format!("cannot open {}: {error}", path.display()))?;
    let found = inspect(&conn).map_err(|error| format!("{}: {error}", path.display()))?;

    if let Some((_, version)) = found {
        report.schema_version = Some(version);
        report.chats = Some(
            conn.query_row("SELECT COUNT(*) FROM conversations", [], |row| row.get(0))
                .map_err(|error| format!("cannot count chats: {error}"))?,
        );
        report.active_runs = Some(active_runs(&conn)?);
    }

    report.store_bytes = Some(store_bytes(data_dir)?);

    Ok(report)
}
