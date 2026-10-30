use std::fs::{File, OpenOptions};
use std::io;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use rusqlite::{Connection, TransactionBehavior};

use crate::store::open::{BUSY_TIMEOUT, inspect};
use crate::store::schema::search_backfill;

pub struct Staged {
    pub generation: u64,
    pub stamp: String,
}

/* FILE is only read; checks run on the copy */
pub fn stage_restore(from: &Path, staged: &Path, current: Option<u64>) -> Result<Staged, String> {
    copy_private(from, staged)?;

    let mut conn = Connection::open(staged)
        .and_then(|conn| conn.busy_timeout(BUSY_TIMEOUT).map(|()| conn))
        .map_err(|error| format!("cannot open the restore copy: {error}"))?;
    let not_markhor = || format!("{} is not a markhor backup", from.display());
    let (meta, version) = match inspect(&conn) {
        Ok(Some(found)) => found,
        Ok(None) => return Err(not_markhor()),
        Err(error) => return Err(format!("{}: {error}", not_markhor())),
    };

    quick_check(&conn)?;

    let generation = meta.journal_generation.max(current.unwrap_or(0)) + 1;

    prepare(&mut conn, generation, version)
        .map_err(|error| format!("cannot prepare the restore copy: {error}"))?;

    let stamp = conn
        .query_row("SELECT strftime('%Y%m%dT%H%M%SZ', 'now')", [], |row| {
            row.get(0)
        })
        .map_err(|error| format!("cannot read the clock: {error}"))?;

    conn.close()
        .map_err(|(_, error)| format!("cannot close the restore copy: {error}"))?;

    Ok(Staged { generation, stamp })
}

fn copy_private(from: &Path, staged: &Path) -> Result<(), String> {
    let mut source =
        File::open(from).map_err(|error| format!("cannot read {}: {error}", from.display()))?;
    let mut target = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(staged)
        .map_err(|error| format!("cannot create {}: {error}", staged.display()))?;

    io::copy(&mut source, &mut target)
        .and_then(|_| target.sync_all())
        .map_err(|error| format!("cannot copy {}: {error}", from.display()))
}

fn quick_check(conn: &Connection) -> Result<(), String> {
    let verdict: String = conn
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|error| format!("backup failed its integrity check: {error}"))?;

    if verdict != "ok" {
        return Err(format!("backup failed its integrity check: {verdict}"));
    }

    Ok(())
}

/* VACUUM may renumber rowids search is keyed on */
fn prepare(conn: &mut Connection, generation: u64, version: i64) -> rusqlite::Result<()> {
    let _: String = conn.query_row("PRAGMA journal_mode = DELETE", [], |row| row.get(0))?;

    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let generation = i64::try_from(generation)
        .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;

    tx.execute(
        "UPDATE environment SET journal_generation = ?1",
        [generation],
    )?;

    if version >= 2 {
        tx.execute("DELETE FROM block_search", [])?;
        tx.execute(&search_backfill(), [])?;
    }

    tx.commit()
}
