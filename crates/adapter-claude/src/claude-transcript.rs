use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use markhor_contract::agent_home::resolve_home;
use markhor_contract::context_window::is_compact_command;
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};

use crate::history::{Entry, parse_entry};
use crate::verdict::{Turn, judge, unknown};
use markhor_contract::unix_time::unix_millis;

pub const CONFIG_DIR_ENV: &str = "CLAUDE_CONFIG_DIR";

const READ_CAP_BYTES: u64 = 50 * 1024 * 1024;
const CLOCK_SLACK_MS: i64 = 5_000;

pub fn default_config_root(
    config_dir: Option<OsString>,
    home: Option<OsString>,
) -> Option<PathBuf> {
    match resolve_home(config_dir.as_deref(), home.as_deref()) {
        Some(dir) => Some(dir),
        None => home
            .filter(|home| !home.is_empty())
            .map(|home| PathBuf::from(home).join(".claude")),
    }
}

pub fn reconcile_session(config_root: Option<&Path>, request: &ReconcileRequest) -> Reconciled {
    let compact = is_compact_command(&request.prompt);
    let slack = match compact {
        true => 0,
        false => CLOCK_SLACK_MS,
    };
    let Some(window_start) = unix_millis(&request.dispatched_at).map(|at| at - slack) else {
        return unknown("dispatch time is not a valid RFC 3339 time");
    };

    let Some(root) = config_root else {
        return unknown("Claude's config folder is not known");
    };

    let path = match find_session_file(root, &request.native_session_id.0) {
        Ok(Some(path)) => path,
        Ok(None) if request.history_expected() => {
            return unknown("Claude's history file for this session is missing");
        }
        Ok(None) => {
            return Reconciled::NotStarted {
                evidence: "no Claude history for this session yet".to_owned(),
            };
        }
        Err(error) => return read_failed(root, &error),
    };

    match read_tail(&path) {
        Ok((bytes, truncated)) => {
            let uuid = request.run_id.to_string();
            let turn = Turn {
                uuid: &uuid,
                prompt: &request.prompt,
                compact,
                shown: &request.shown_text,
                steers: &request.steers,
            };

            judge_history(&bytes, truncated, &turn, window_start)
        }
        Err(error) => read_failed(&path, &error),
    }
}

fn judge_history(bytes: &[u8], truncated: bool, turn: &Turn<'_>, window_start: i64) -> Reconciled {
    let entries: Vec<Entry> = bytes
        .split(|byte| *byte == b'\n')
        .filter_map(|line| std::str::from_utf8(line).ok())
        .filter(|line| !line.trim().is_empty())
        .filter_map(parse_entry)
        .collect();

    if entries.is_empty() {
        return unknown("Claude's history could not be read");
    }

    let window_in_tail = entries
        .iter()
        .filter_map(|entry| entry.at)
        .min()
        .is_some_and(|earliest| earliest < window_start);

    if truncated && !window_in_tail {
        return unknown("Claude's history is too long to check");
    }

    judge(&entries, turn, window_start)
}

pub(crate) fn find_session_file(root: &Path, session: &str) -> io::Result<Option<PathBuf>> {
    let projects = match std::fs::read_dir(root.join("projects")) {
        Ok(projects) => projects,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };

    let file_name = format!("{session}.jsonl");

    for project in projects {
        let candidate = project?.path().join(&file_name);

        if candidate.is_file() {
            return Ok(Some(candidate));
        }
    }

    Ok(None)
}

/* read-only: never open for writing */
fn read_tail(path: &Path) -> io::Result<(Vec<u8>, bool)> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    let truncated = length > READ_CAP_BYTES;

    if truncated {
        file.seek(SeekFrom::Start(length - READ_CAP_BYTES))?;
    }

    let mut bytes = Vec::new();

    file.take(READ_CAP_BYTES).read_to_end(&mut bytes)?;

    if truncated {
        let first_line_end = bytes.iter().position(|byte| *byte == b'\n').unwrap_or(0);

        bytes.drain(..first_line_end);
    }

    Ok((bytes, truncated))
}

fn read_failed(path: &Path, error: &io::Error) -> Reconciled {
    tracing::warn!(path = %path.display(), %error, "could not read claude history");

    unknown(&format!(
        "could not read Claude's history: {}",
        error.kind()
    ))
}

#[cfg(test)]
mod tests {
    use super::default_config_root;
    use std::path::PathBuf;

    #[test]
    fn config_dir_beats_home_and_empty_is_absent() {
        let explicit = default_config_root(Some("/c".into()), Some("/h".into()));
        let home = default_config_root(Some("".into()), Some("/h".into()));
        let neither = default_config_root(None, Some("".into()));

        assert_eq!(explicit, Some(PathBuf::from("/c")));
        assert_eq!(home, Some(PathBuf::from("/h/.claude")));
        assert_eq!(neither, None);
    }

    #[test]
    fn a_tilde_config_dir_expands_and_an_unresolved_one_is_skipped() {
        let tilde = default_config_root(Some("~/c".into()), Some("/h".into()));
        let bare = default_config_root(Some("~".into()), Some("/h".into()));
        let unresolved = default_config_root(Some("~/c".into()), None);

        assert_eq!(tilde, Some(PathBuf::from("/h/c")));
        assert_eq!(bare, Some(PathBuf::from("/h")));
        assert_eq!(unresolved, None);
    }
}
