use std::fs::File;
use std::io::Read;
use std::ops::Deref;
use std::path::Path;
use std::time::{Duration, Instant};

use rusqlite::{Connection, OpenFlags};

use crate::session_copy::{copy_within, private_dir, sidecar, sidecars, stamp};

/* a live OpenCode may hold the write lock */
const BUSY: Duration = Duration::from_secs(2);
/* under the server's read timeout */
const DEADLINE: Duration = Duration::from_secs(8);
const PROGRESS_STEP: i32 = 1000;
pub(crate) const SNAPSHOT_CAP: u64 = 512 * 1024 * 1024;

#[derive(Debug)]
pub enum OpenError {
    Sqlite(rusqlite::Error),
    /* the private copy is too big to make */
    TooLarge,
    /* the store changed while it was copied */
    Changed,
    /* tables or columns are not what import expects */
    Unrecognised,
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sqlite(error) => error.fmt(f),
            Self::TooLarge => f.write_str("the store is too large to copy"),
            Self::Changed => f.write_str("the store changed while it was copied"),
            Self::Unrecognised => f.write_str("OpenCode history format not recognised"),
        }
    }
}

impl From<rusqlite::Error> for OpenError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

impl From<std::io::Error> for OpenError {
    fn from(error: std::io::Error) -> Self {
        Self::Sqlite(rusqlite::Error::ToSqlConversionFailure(Box::new(error)))
    }
}

/* copy dir removed on drop */
pub struct OpenedStore {
    conn: Connection,
    _copy: Option<tempfile::TempDir>,
}

impl Deref for OpenedStore {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        &self.conn
    }
}

/* header byte 18 is 2 in WAL mode */
fn is_wal_mode(path: &Path) -> std::io::Result<bool> {
    let mut header = [0u8; 20];

    File::open(path)?.read_exact(&mut header)?;

    Ok(header[18] == 2)
}

fn finish(
    conn: Connection,
    deadline: Instant,
    copy: Option<tempfile::TempDir>,
) -> Result<OpenedStore, OpenError> {
    conn.busy_timeout(BUSY)?;
    conn.pragma_update(None, "query_only", true)?;
    conn.progress_handler(PROGRESS_STEP, Some(move || Instant::now() >= deadline));

    Ok(OpenedStore { conn, _copy: copy })
}

type Stamp = (u64, std::time::SystemTime);

/* a vanished sidecar mid-copy is a change */
fn stamps(path: &Path, with_wal: bool) -> Result<(Stamp, Option<Stamp>), OpenError> {
    let wal = match with_wal {
        true => Some(stamp(&sidecar(path, "-wal")).map_err(|_| OpenError::Changed)?),
        false => None,
    };

    Ok((stamp(path)?, wal))
}

fn copy_budgeted(
    from: &Path,
    to: &Path,
    deadline: Instant,
    left: &mut u64,
) -> Result<(), OpenError> {
    match copy_within(from, to, deadline, left) {
        Err(error) if error.kind() == std::io::ErrorKind::FileTooLarge => Err(OpenError::TooLarge),
        other => Ok(other?),
    }
}

/* copies the store and -wal, not -shm */
fn snapshot(
    path: &Path,
    cap: u64,
    deadline: Instant,
    between: &dyn Fn(),
) -> Result<OpenedStore, OpenError> {
    let shape = sidecars(path);
    let with_wal = shape.0;
    let before = stamps(path, with_wal)?;

    if before.0.0 + before.1.map_or(0, |wal| wal.0) > cap {
        return Err(OpenError::TooLarge);
    }

    let dir = private_dir()?;
    let copy = dir.path().join("opencode.db");
    let mut left = cap;

    copy_budgeted(path, &copy, deadline, &mut left)?;

    if with_wal {
        let target = sidecar(&copy, "-wal");

        copy_budgeted(&sidecar(path, "-wal"), &target, deadline, &mut left)?;
    }

    between();

    if sidecars(path) != shape || stamps(path, with_wal)? != before {
        return Err(OpenError::Changed);
    }

    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;

    finish(
        Connection::open_with_flags(&copy, flags)?,
        deadline,
        Some(dir),
    )
}

fn open_live(path: &Path, deadline: Instant) -> Result<OpenedStore, OpenError> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;

    finish(Connection::open_with_flags(path, flags)?, deadline, None)
}

fn open_with(path: &Path, cap: u64, between: &dyn Fn()) -> Result<OpenedStore, OpenError> {
    let deadline = Instant::now() + DEADLINE;
    let invalid = || rusqlite::Error::InvalidPath(path.to_owned());

    match sidecars(path) {
        (true, true) => snapshot(path, cap, deadline, between),
        (false, false) if is_wal_mode(path).map_err(|_| invalid())? => {
            snapshot(path, cap, deadline, between)
        }
        (false, false) => open_live(path, deadline),
        _ => Err(invalid().into()),
    }
}

/* never creates or writes beside OpenCode's files */
pub fn open_read_only(path: &Path) -> Result<OpenedStore, OpenError> {
    open_with(path, SNAPSHOT_CAP, &|| {})
}

#[cfg(test)]
pub(crate) fn open_with_hooks(
    path: &Path,
    cap: u64,
    between: &dyn Fn(),
) -> Result<OpenedStore, OpenError> {
    open_with(path, cap, between)
}
