use std::path::Path;

use rusqlite::Connection;

use crate::maintenance::disk::free_bytes;
use crate::maintenance::status::{active_runs, store_bytes};
use crate::store::lock::lock_data_dir;
use crate::store::open::{BUSY_TIMEOUT, DATABASE_FILE, inspect};

#[derive(Debug, PartialEq, Eq)]
pub struct CompactReport {
    pub before: u64,
    pub after: u64,
}

/* offline: the folder lock keeps servers out */
pub fn compact_database(data_dir: &Path) -> Result<CompactReport, String> {
    let path = data_dir.join(DATABASE_FILE);

    if !path.is_file() {
        return Err(format!("no markhor database at {}", path.display()));
    }

    let _lock = lock_data_dir(data_dir)
        .map_err(|error| format!("{error}; stop that server before compacting"))?;
    let conn = Connection::open(&path)
        .and_then(|conn| conn.busy_timeout(BUSY_TIMEOUT).map(|()| conn))
        .map_err(|error| format!("cannot open {}: {error}", path.display()))?;

    match inspect(&conn) {
        Ok(Some(_)) => {}
        Ok(None) => return Err(format!("{} is not a markhor database", path.display())),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    }

    refuse_active_runs(&conn)?;

    let before = store_bytes(data_dir)?;

    refuse_low_disk(data_dir, before)?;
    run_compaction(&conn)?;

    Ok(CompactReport {
        before,
        after: store_bytes(data_dir)?,
    })
}

fn refuse_active_runs(conn: &Connection) -> Result<(), String> {
    match active_runs(conn)? {
        0 => Ok(()),
        count => Err(format!(
            "{count} run(s) are still marked active; start the server once so it recovers them, stop it, then compact"
        )),
    }
}

/* VACUUM rewrites the file beside the original */
fn refuse_low_disk(data_dir: &Path, needed: u64) -> Result<(), String> {
    let free = free_bytes(data_dir)?;

    match free < needed {
        true => Err(format!(
            "not enough free disk to compact: {free} bytes free, {needed} needed"
        )),
        false => Ok(()),
    }
}

fn run_compaction(conn: &Connection) -> Result<(), String> {
    checkpoint(conn)?;
    conn.execute_batch("VACUUM")
        .map_err(|error| format!("compaction failed; the store is unchanged: {error}"))?;

    checkpoint(conn)
}

fn checkpoint(conn: &Connection) -> Result<(), String> {
    let busy: i64 = conn
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
        .map_err(|error| format!("cannot checkpoint the log: {error}"))?;

    match busy {
        0 => Ok(()),
        _ => Err("the log is in use by another process; try again".to_owned()),
    }
}
