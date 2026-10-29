use std::io;
use std::path::Path;

use zenro_contract::context_window::is_compact_command;
use zenro_contract::reconcile::{ReconcileRequest, Reconciled};

use crate::history::{Entry, parse_entry};
use crate::session_file::{PiDirs, find_session};
use crate::verdict::{judge, judge_compaction, unknown};
use zenro_contract::unix_time::unix_millis;

const READ_CAP_BYTES: u64 = 50 * 1024 * 1024;

/* read-only: never opens pi's files for writing */
pub fn reconcile_session(dirs: &PiDirs, request: &ReconcileRequest) -> Reconciled {
    /* an account's sessions live under its own agent folder */
    let account_dirs = request.config_dir.clone().map(|agent| PiDirs {
        agent: Some(agent),
        ..dirs.clone()
    });
    let dirs = account_dirs.as_ref().unwrap_or(dirs);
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

    match read_entries(&path) {
        Ok(Some(entries)) if entries.is_empty() => unknown("pi's history could not be read"),
        Ok(Some(entries)) if compacts => judge_compaction(&entries, dispatched),
        Ok(Some(entries)) => judge(&entries, &request.prompt, dispatched, &request.shown_text),
        Ok(None) => unknown("pi's history is too long to check"),
        Err(error) => read_failed(&path, &error),
    }
}

/* None when over the read cap */
fn read_entries(path: &Path) -> io::Result<Option<Vec<Entry>>> {
    if std::fs::metadata(path)?.len() > READ_CAP_BYTES {
        return Ok(None);
    }

    let bytes = std::fs::read(path)?;

    Ok(Some(
        bytes
            .split(|byte| *byte == b'\n')
            .filter_map(|line| std::str::from_utf8(line).ok())
            .filter(|line| !line.trim().is_empty())
            .filter_map(parse_entry)
            .collect(),
    ))
}

fn read_failed(path: &Path, error: &io::Error) -> Reconciled {
    tracing::warn!(path = %path.display(), %error, "could not read pi history");

    unknown(&format!("could not read pi's history: {}", error.kind()))
}
