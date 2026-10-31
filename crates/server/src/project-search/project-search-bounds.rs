use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use markhor_contract::reply::ErrorCode;

use crate::op_error::OpError;
use crate::project_search::args::Mode;
use crate::project_search::index_list::{ListFailed, MAX_PATHS, list_repo_bytes};
use crate::project_search::index_scan::in_scope;

const CHECK_EVERY: usize = 256;

#[derive(Clone, Copy)]
pub struct SizeLimits {
    /* a file over this is never handed to git */
    pub cap: u64,
    /* an argument list this long still starts git */
    pub max_skipped: usize,
    pub time: Duration,
}

pub enum Bounded {
    /* literal paths for git to leave out */
    Skip(Vec<String>),
    NotARepo,
    TimedOut,
}

enum Stop {
    Cancelled,
    TooManyFiles,
    TooManyLarge,
    /* a path git cannot be told to skip */
    Unnameable,
}

/* setting the flag stops the scan; dropping the request does it */
struct CancelOnDrop(Arc<AtomicBool>);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/* git grep loads a whole file before it can tell it is binary; `hold` is
the caller's admission slot, kept until the blocking scan has stopped */
pub async fn oversized<H: Send + Sync + 'static>(
    root: &Path,
    mode: Mode,
    within: Option<&Path>,
    limits: SizeLimits,
    hold: Arc<H>,
) -> Result<Bounded, OpError> {
    let cancel = Arc::new(AtomicBool::new(false));
    let _stop = CancelOnDrop(cancel.clone());

    let work = async {
        let listed = match mode {
            Mode::Repo => match list_repo_bytes(root, within.and_then(Path::to_str)).await {
                Ok(Some(paths)) => Some(paths),
                Ok(None) => return Ok(Bounded::NotARepo),
                Err(ListFailed::TimedOut) => return Ok(Bounded::TimedOut),
                Err(ListFailed::TooLarge) => return Err(refuse(Stop::TooManyFiles)),
                Err(other) => {
                    return Err(OpError::rejected(
                        ErrorCode::GitFailed,
                        format!("cannot list files: {other}"),
                    ));
                }
            },
            Mode::NoIndex => None,
        };

        let (root, within) = (root.to_path_buf(), within.map(Path::to_path_buf));

        let scanned = tokio::task::spawn_blocking(move || {
            let _hold = hold;

            scan(&root, listed, within.as_deref(), limits, &cancel)
        })
        .await
        .map_err(|error| OpError::Persistence(format!("size check failed: {error}")))?;

        scanned.map(Bounded::Skip).map_err(refuse)
    };

    tokio::time::timeout(limits.time, work)
        .await
        .unwrap_or(Ok(Bounded::TimedOut))
}

fn refuse(stop: Stop) -> OpError {
    let message = match stop {
        Stop::TooManyFiles => "the folder has too many files to search safely",
        Stop::TooManyLarge => "too many large files to search safely",
        Stop::Unnameable => "a large file with an unreadable name cannot be left out of the search",
        Stop::Cancelled => "the search was cancelled",
    };

    OpError::rejected(ErrorCode::Unsupported, message)
}

/* files in scope past the cap, or whose size cannot be read */
fn scan(
    root: &Path,
    listed: Option<Vec<Vec<u8>>>,
    within: Option<&Path>,
    limits: SizeLimits,
    cancel: &AtomicBool,
) -> Result<Vec<String>, Stop> {
    let scope = within.and_then(Path::to_str);

    let names = match listed {
        Some(paths) => paths,
        None => walk(root, within, cancel)?,
    };

    let mut skipped = Vec::new();

    for (seen, name) in names.iter().enumerate() {
        if seen % CHECK_EVERY == 0 && cancel.load(Ordering::Relaxed) {
            return Err(Stop::Cancelled);
        }

        if !in_scope(&String::from_utf8_lossy(name), scope) {
            continue;
        }

        let path = root.join(OsStr::from_bytes(name));

        let unsafe_to_read = std::fs::symlink_metadata(&path)
            .map_or(true, |meta| meta.is_file() && meta.len() > limits.cap);

        if !unsafe_to_read {
            continue;
        }

        skipped.push(String::from_utf8(name.clone()).map_err(|_| Stop::Unnameable)?);

        if skipped.len() > limits.max_skipped {
            return Err(Stop::TooManyLarge);
        }
    }

    Ok(skipped)
}

/* no listing command works outside a repo; links are never followed */
fn walk(root: &Path, within: Option<&Path>, cancel: &AtomicBool) -> Result<Vec<Vec<u8>>, Stop> {
    let start = within.map_or_else(|| root.to_path_buf(), |within| root.join(within));
    let mut pending: Vec<PathBuf> = vec![start];
    let mut files = Vec::new();

    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            /* a file filter names a file, not a folder */
            push_relative(root, &dir, &mut files);
            continue;
        };

        for entry in entries.flatten() {
            if files.len() % CHECK_EVERY == 0 && cancel.load(Ordering::Relaxed) {
                return Err(Stop::Cancelled);
            }

            match entry.file_type() {
                Ok(kind) if kind.is_dir() && entry.file_name() != ".git" => {
                    pending.push(entry.path());
                }
                Ok(kind) if kind.is_dir() => {}
                _ => push_relative(root, &entry.path(), &mut files),
            }

            if files.len() > MAX_PATHS {
                return Err(Stop::TooManyFiles);
            }
        }
    }

    Ok(files)
}

fn push_relative(root: &Path, path: &Path, files: &mut Vec<Vec<u8>>) {
    if let Ok(relative) = path.strip_prefix(root) {
        files.push(relative.as_os_str().as_bytes().to_vec());
    }
}

#[cfg(test)]
#[path = "project-search-bounds-tests.rs"]
mod tests;
