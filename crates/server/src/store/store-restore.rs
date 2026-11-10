use std::fs::{self, File};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};

use crate::access::private_file::lock_private;
use crate::store::lock::{DataDirLock, lock_data_dir};
use crate::store::open::{BUSY_TIMEOUT, DATABASE_FILE, inspect, read_only_flags};
use crate::store::restore_stage::stage_restore;

const SIDECARS: [&str; 2] = ["-wal", "-shm"];

#[derive(Debug)]
pub struct RestoreReport {
    pub generation: u64,
    pub previous: Option<PathBuf>,
}

pub fn restore_database(data_dir: &Path, from: &Path) -> Result<RestoreReport, String> {
    fs::create_dir_all(data_dir)
        .map_err(|error| format!("cannot create {}: {error}", data_dir.display()))?;

    let lock = lock_data_dir(data_dir)
        .map_err(|error| format!("{error}; stop that server before restoring"))?;

    restore_locked(data_dir, from, &lock)
}

/* the live file is replaced, never absent */
pub fn restore_locked(
    data_dir: &Path,
    from: &Path,
    _held: &DataDirLock,
) -> Result<RestoreReport, String> {
    let current = data_dir.join(DATABASE_FILE);
    /* lockless CLI openers share it; none mid-swap */
    let _openers = lock_private(&current)?;

    refuse_split_files(from, &current)?;

    let generation = current_generation(&current)?;
    let staged = data_dir.join(format!("{DATABASE_FILE}.restoring"));

    for suffix in ["", "-journal", "-wal", "-shm"] {
        remove_if_present(&sidecar(&staged, suffix))?;
    }

    let staged_ok = match stage_restore(from, &staged, generation) {
        Ok(staged_ok) => staged_ok,
        Err(error) => {
            if let Err(cleanup) = remove_if_present(&staged) {
                tracing::warn!(%cleanup, "cannot remove a partial restore copy");
            }

            return Err(error);
        }
    };
    let previous = keep_aside(&current, &staged_ok.stamp)?;

    /* link and sidecar removal durable before replacing */
    sync_dir(data_dir)?;
    fs::rename(&staged, &current)
        .map_err(|error| format!("cannot install the restored database: {error}"))?;
    sync_dir(data_dir)?;

    Ok(RestoreReport {
        generation: staged_ok.generation,
        previous,
    })
}

pub fn sync_dir(dir: &Path) -> Result<(), String> {
    File::open(dir)
        .and_then(|dir| dir.sync_all())
        .map_err(|error| format!("cannot sync {}: {error}", dir.display()))
}

fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();

    name.push(suffix);

    PathBuf::from(name)
}

/* a lone -wal would corrupt the installed file */
fn refuse_split_files(from: &Path, current: &Path) -> Result<(), String> {
    let from_wal = sidecar(from, "-wal");

    if from_wal.exists() {
        return Err(format!(
            "{} exists; restore only single-file backups from markhor backup",
            from_wal.display()
        ));
    }

    let orphan = SIDECARS
        .iter()
        .map(|suffix| sidecar(current, suffix))
        .find(|path| !current.exists() && path.exists());

    match orphan {
        Some(path) => Err(format!(
            "{} has no database beside it; move it away first",
            path.display()
        )),
        None => Ok(()),
    }
}

fn current_generation(current: &Path) -> Result<Option<u64>, String> {
    if !current.exists() {
        return Ok(None);
    }

    let unreadable = |detail: String| {
        format!(
            "current database {} cannot be read ({detail}); move it out of the folder to restore",
            current.display()
        )
    };
    let conn = Connection::open_with_flags(current, read_only_flags())
        .and_then(|conn| conn.busy_timeout(BUSY_TIMEOUT).map(|()| conn))
        .map_err(|error| unreadable(error.to_string()))?;

    inspect(&conn)
        .map(|found| found.map(|(meta, _)| meta.journal_generation))
        .map_err(|error| unreadable(error.to_string()))
}

fn keep_aside(current: &Path, stamp: &str) -> Result<Option<PathBuf>, String> {
    if !current.exists() {
        return Ok(None);
    }

    let aside = current.with_file_name(format!("{DATABASE_FILE}.before-restore-{stamp}"));

    if aside.exists() {
        return Err(format!(
            "{} already exists; retry in a second",
            aside.display()
        ));
    }

    checkpoint(current)?;
    fs::hard_link(current, &aside).map_err(|error| {
        format!(
            "cannot keep {} as {}: {error}",
            current.display(),
            aside.display()
        )
    })?;

    for suffix in SIDECARS {
        remove_if_present(&sidecar(current, suffix))?;
    }

    Ok(Some(aside))
}

/* a stale WAL would replay onto the restore */
fn checkpoint(current: &Path) -> Result<(), String> {
    let failed =
        |error: rusqlite::Error| format!("cannot checkpoint {}: {error}", current.display());
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(current, flags)
        .and_then(|conn| conn.busy_timeout(BUSY_TIMEOUT).map(|()| conn))
        .map_err(failed)?;
    let busy: i64 = conn
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
        .map_err(failed)?;

    conn.close().map_err(|(_, error)| failed(error))?;

    if busy != 0 {
        return Err(format!(
            "{} is still in use; close other markhor commands and retry",
            current.display()
        ));
    }

    Ok(())
}

fn remove_if_present(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("cannot remove {}: {error}", path.display())),
    }
}
