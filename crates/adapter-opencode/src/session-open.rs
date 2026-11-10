use std::fs::File;
use std::io::{Read, Write};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rusqlite::{Connection, OpenFlags};

/* a live OpenCode may hold the write lock */
const BUSY: Duration = Duration::from_secs(2);
/* under the server's read timeout */
const DEADLINE: Duration = Duration::from_secs(8);
const PROGRESS_STEP: i32 = 1000;
pub(crate) const SNAPSHOT_CAP: u64 = 512 * 1024 * 1024;
const CHUNK: usize = 1024 * 1024;

fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();

    name.push(suffix);

    name.into()
}

#[derive(Debug)]
pub enum OpenError {
    Sqlite(rusqlite::Error),
    /* the private copy is too big to make */
    TooLarge,
    /* the store changed while it was copied */
    Changed,
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sqlite(error) => error.fmt(f),
            Self::TooLarge => f.write_str("the store is too large to copy"),
            Self::Changed => f.write_str("the store changed while it was copied"),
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

/* the connection, plus the private copy it reads, removed on drop */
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

fn stamp(path: &Path) -> std::io::Result<(u64, std::time::SystemTime)> {
    let meta = std::fs::metadata(path)?;

    Ok((meta.len(), meta.modified()?))
}

fn timed_out() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::TimedOut, "copying the store timed out")
}

fn copy_within(from: &Path, to: &Path, deadline: Instant) -> std::io::Result<()> {
    let mut source = File::open(from)?;
    let mut target = File::create_new(to)?;
    let mut buffer = vec![0u8; CHUNK];

    loop {
        if Instant::now() >= deadline {
            return Err(timed_out());
        }

        let read = source.read(&mut buffer)?;

        if read == 0 {
            return target.flush();
        }

        target.write_all(&buffer[..read])?;
    }
}

fn sidecars(path: &Path) -> (bool, bool) {
    (
        sidecar(path, "-wal").exists(),
        sidecar(path, "-shm").exists(),
    )
}

/* private copy of a WAL store that has no sidecars */
fn snapshot(
    path: &Path,
    cap: u64,
    deadline: Instant,
    between: &dyn Fn(),
) -> Result<OpenedStore, OpenError> {
    let before = stamp(path)?;

    if before.0 > cap {
        return Err(OpenError::TooLarge);
    }

    let dir = tempfile::Builder::new()
        .prefix("markhor-opencode-")
        .tempdir()?;
    let copy = dir.path().join("opencode.db");

    copy_within(path, &copy, deadline)?;
    between();

    match (sidecars(path), stamp(path)?) {
        ((false, false), after) if after == before => {
            let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;

            finish(
                Connection::open_with_flags(&copy, flags)?,
                deadline,
                Some(dir),
            )
        }
        ((true, true), _) => open_live(path, deadline),
        _ => Err(OpenError::Changed),
    }
}

fn open_live(path: &Path, deadline: Instant) -> Result<OpenedStore, OpenError> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;

    finish(Connection::open_with_flags(path, flags)?, deadline, None)
}

fn open_with(path: &Path, cap: u64, between: &dyn Fn()) -> Result<OpenedStore, OpenError> {
    let deadline = Instant::now() + DEADLINE;
    let invalid = || rusqlite::Error::InvalidPath(path.to_owned());

    match sidecars(path) {
        (true, true) => open_live(path, deadline),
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
