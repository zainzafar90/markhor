use std::io;
use std::path::Path;

use markhor_contract::context_window::is_compact_command;
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};

use crate::boundary::account_dirs;
use crate::history::{Entry, parse_entry};
use crate::session_file::{PiDirs, find_session};
use crate::verdict::{judge, judge_compaction, unknown};
use markhor_contract::unix_time::unix_millis;

const READ_CAP_BYTES: u64 = 50 * 1024 * 1024;
const ANY_TIME: i64 = i64::MIN / 2;

/* read-only: never opens pi's files for writing */
pub fn reconcile_session(dirs: &PiDirs, request: &ReconcileRequest) -> Reconciled {
    let dirs = &account_dirs(dirs, request.config_dir.as_deref());
    let compacts = is_compact_command(&request.prompt);

    if request.prompt.starts_with('/') && !compacts {
        return unknown("pi may have expanded this command before saving it");
    }

    let Some(dispatched) = unix_millis(&request.dispatched_at) else {
        return unknown("dispatch time is not a valid RFC 3339 time");
    };

    let dir = match dirs.session_dir(Path::new(&request.cwd)) {
        Ok(dir) => dir,
        Err(reason) => return unknown(&reason),
    };

    let path = match find_session(&dir, &request.native_session_id.0) {
        Ok(Some(path)) => path,
        Ok(None) if request.history_expected() => {
            return unknown("pi's history file for this session is missing");
        }
        Ok(None) => {
            return Reconciled::NotStarted {
                evidence: "no pi history for this session yet".to_owned(),
            };
        }
        Err(error) => return read_failed(&dir, &error),
    };

    let boundary = request.transcript_boundary;
    /* position replaces the clock once a boundary is known */
    let dispatched = boundary.map_or(dispatched, |_| ANY_TIME);

    match read_entries(&path, boundary) {
        Ok(Some(entries)) if boundary.is_none() && entries.is_empty() => {
            unknown("pi's history could not be read")
        }
        Ok(Some(entries)) if compacts => judge_compaction(&entries, dispatched),
        Ok(Some(entries)) => judge(&entries, &request.prompt, dispatched, &request.shown_text),
        Ok(None) => unknown("pi's history is too long to check"),
        Err(error) => read_failed(&path, &error),
    }
}

/* none when over the read cap */
fn read_entries(path: &Path, boundary: Option<u64>) -> io::Result<Option<Vec<Entry>>> {
    if std::fs::metadata(path)?.len() > READ_CAP_BYTES {
        return Ok(None);
    }

    let bytes = std::fs::read(path)?;
    let bytes = after_boundary(&bytes, boundary)?;
    let entries: Vec<Entry> = bytes
        .split(|byte| *byte == b'\n')
        .filter_map(|line| std::str::from_utf8(line).ok())
        .filter(|line| !line.trim().is_empty())
        .filter_map(parse_entry)
        .collect();

    if boundary.is_some() && entries.is_empty() && !bytes.trim_ascii().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "no readable entries",
        ));
    }

    Ok(Some(entries))
}

/* a cut inside a line drops that line's rest */
fn after_boundary(bytes: &[u8], boundary: Option<u64>) -> io::Result<&[u8]> {
    let Some(at) = boundary else {
        return Ok(bytes);
    };

    let rest = usize::try_from(at)
        .ok()
        .and_then(|start| Some((start, bytes.get(start..)?)));

    let Some((start, rest)) = rest else {
        /* the file shrank: it is not the one we marked */
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "history shorter than boundary",
        ));
    };

    if start == 0 || bytes[start - 1] == b'\n' {
        return Ok(rest);
    }

    Ok(match rest.iter().position(|byte| *byte == b'\n') {
        Some(newline) => &rest[newline + 1..],
        None => &[],
    })
}

fn read_failed(path: &Path, error: &io::Error) -> Reconciled {
    tracing::warn!(path = %path.display(), %error, "could not read pi history");

    unknown(&format!("could not read pi's history: {}", error.kind()))
}
