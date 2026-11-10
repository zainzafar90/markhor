use std::io::Read;
use std::path::Path;
use std::time::{Duration, Instant};

use markhor_contract::session_lines::LINE_CAP;
use rusqlite::{Connection, OpenFlags, params};

/* a live OpenCode may hold the write lock */
const BUSY: Duration = Duration::from_secs(2);
/* under the server's read timeout */
const DEADLINE: Duration = Duration::from_secs(8);
const PROGRESS_STEP: i32 = 1000;
const TITLE_CHARS: usize = 256;

fn sidecar(path: &Path, suffix: &str) -> std::path::PathBuf {
    let mut name = path.as_os_str().to_owned();

    name.push(suffix);

    name.into()
}

#[derive(Debug)]
pub enum OpenError {
    Sqlite(rusqlite::Error),
    /* reading would create sidecars beside OpenCode's store */
    WalNeedsSidecars,
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sqlite(error) => error.fmt(f),
            Self::WalNeedsSidecars => f.write_str("the store is in WAL mode without sidecars"),
        }
    }
}

impl From<rusqlite::Error> for OpenError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

/* header byte 18 is 2 in WAL mode */
fn is_wal_mode(path: &Path) -> std::io::Result<bool> {
    let mut header = [0u8; 20];

    std::fs::File::open(path)?.read_exact(&mut header)?;

    Ok(header[18] == 2)
}

/* read-only, never creates or writes beside OpenCode's files */
pub fn open_read_only(path: &Path) -> Result<Connection, OpenError> {
    let wal = sidecar(path, "-wal").exists();
    let shm = sidecar(path, "-shm").exists();
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;

    /* normal locking, no immutable bypass */
    let conn = match (wal, shm) {
        (true, true) => Connection::open_with_flags(path, flags)?,
        (false, false)
            if is_wal_mode(path).map_err(|_| rusqlite::Error::InvalidPath(path.to_owned()))? =>
        {
            return Err(OpenError::WalNeedsSidecars);
        }
        (false, false) => Connection::open_with_flags(path, flags)?,
        _ => return Err(rusqlite::Error::InvalidPath(path.to_owned()).into()),
    };
    let deadline = Instant::now() + DEADLINE;

    conn.busy_timeout(BUSY)?;
    conn.pragma_update(None, "query_only", true)?;
    conn.progress_handler(PROGRESS_STEP, Some(move || Instant::now() >= deadline));

    Ok(conn)
}

/* oversized ids and paths are skipped, not truncated */
const BOUNDED: &str = "length(CAST(id AS BLOB)) <= 128 AND length(CAST(directory AS BLOB)) <= 4096";

#[derive(Debug, Clone)]
pub struct SessionHead {
    pub id: String,
    pub title: String,
    pub directory: String,
    pub modified_ms: u64,
}

fn head_of(row: &rusqlite::Row<'_>) -> rusqlite::Result<(String, String, String, i64)> {
    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
}

fn to_head((id, title, directory, updated): (String, String, String, i64)) -> Option<SessionHead> {
    let modified_ms = u64::try_from(updated).ok()?;

    Some(SessionHead {
        id,
        title,
        directory,
        modified_ms,
    })
}

/* top-level sessions, newest first; malformed rows skipped */
pub fn heads(conn: &Connection, limit: usize) -> rusqlite::Result<Vec<SessionHead>> {
    let mut statement = conn.prepare(&format!(
        "SELECT id, substr(title, 1, {TITLE_CHARS}), directory, time_updated FROM session
         WHERE parent_id IS NULL AND {BOUNDED}
         ORDER BY time_updated DESC, id DESC LIMIT ?1"
    ))?;
    let rows = statement.query_map(params![limit as i64], head_of)?;
    let mut found = Vec::new();

    for row in rows {
        match row {
            Ok(row) => found.extend(to_head(row)),
            Err(error) => tracing::warn!(%error, "skipped a malformed opencode session row"),
        }
    }

    Ok(found)
}

pub fn head(conn: &Connection, id: &str) -> rusqlite::Result<Option<(SessionHead, bool)>> {
    let mut statement = conn.prepare(&format!(
        "SELECT id, substr(title, 1, {TITLE_CHARS}), directory, time_updated,
                parent_id IS NOT NULL
         FROM session WHERE id = ?1 AND {BOUNDED}"
    ))?;
    let mut rows = statement.query(params![id])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let child: bool = row.get(4)?;

    Ok(to_head(head_of(row)?).map(|head| (head, child)))
}

/* first typed user prompt */
pub fn first_prompt(conn: &Connection, id: &str) -> rusqlite::Result<Option<String>> {
    let mut statement = conn.prepare(
        "SELECT json_extract(p.data, '$.text') FROM part p
         JOIN message m ON m.id = p.message_id
         WHERE p.session_id = ?1 AND length(p.data) <= ?2
           AND json_extract(m.data, '$.role') = 'user'
           AND json_extract(p.data, '$.type') = 'text'
           AND COALESCE(json_extract(p.data, '$.synthetic'), 0) = 0
         ORDER BY m.time_created, m.id, p.time_created, p.id LIMIT 1",
    )?;
    let mut rows = statement.query(params![id, LINE_CAP as i64])?;

    match rows.next()? {
        Some(row) => row.get(0),
        None => Ok(None),
    }
}

pub fn size_bytes(conn: &Connection, id: &str) -> rusqlite::Result<u64> {
    let bytes: i64 = conn.query_row(
        "SELECT COALESCE(SUM(length(data)), 0) FROM part WHERE session_id = ?1",
        params![id],
        |row| row.get(0),
    )?;

    Ok(u64::try_from(bytes).unwrap_or(0))
}

/* one typed text part in conversation order */
pub fn each_text(
    conn: &Connection,
    id: &str,
    mut visit: impl FnMut(&str, &str),
) -> rusqlite::Result<()> {
    let mut statement = conn.prepare(
        "SELECT json_extract(m.data, '$.role'), json_extract(p.data, '$.text')
         FROM part p JOIN message m ON m.id = p.message_id
         WHERE p.session_id = ?1 AND length(p.data) <= ?2
           AND json_extract(p.data, '$.type') = 'text'
           AND COALESCE(json_extract(p.data, '$.synthetic'), 0) = 0
         ORDER BY m.time_created, m.id, p.time_created, p.id",
    )?;
    let mut rows = statement.query(params![id, LINE_CAP as i64])?;

    while let Some(row) = rows.next()? {
        match (
            row.get::<_, Option<String>>(0),
            row.get::<_, Option<String>>(1),
        ) {
            (Ok(Some(role)), Ok(Some(text))) => visit(&role, &text),
            _ => tracing::warn!("skipped a malformed opencode part"),
        }
    }

    Ok(())
}
