use std::fs::{File, Metadata};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

use markhor_contract::reply::ErrorCode;

use crate::files::write_fd::Dir;
use crate::files::write_path::{FsWords, descend_all, fs_error};
use crate::op_error::OpError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pin {
    Trusted,
    Exact,
}

pub struct Opened {
    pub file: File,
    pub metadata: Metadata,
    pub resolved: PathBuf,
}

impl Opened {
    pub fn real_file(&self) -> (u64, u64) {
        (self.metadata.dev(), self.metadata.ino())
    }
}

const OUTSIDE: &str = "the file resolves outside the chat folder";

const FILE_WORDS: FsWords = FsWords {
    outside: OUTSIDE,
    missing: "no file at that path",
    failed: "cannot open the file",
};

const FOLDER_WORDS: FsWords = FsWords {
    outside: OUTSIDE,
    missing: "the reference folder is gone",
    failed: "cannot open the folder",
};

fn missing() -> OpError {
    OpError::rejected(ErrorCode::PathNotFound, FILE_WORDS.missing)
}

fn outside() -> OpError {
    OpError::rejected(ErrorCode::PathOutsideHome, OUTSIDE)
}

fn open_root(root: &Path, pin: Pin) -> Result<Dir, OpError> {
    let opened = match pin {
        Pin::Trusted => Dir::open_root(root),
        Pin::Exact => Dir::open_pinned(root),
    };

    opened.map_err(|error| fs_error(error, &FOLDER_WORDS))
}

/* follow links once, then re-walk without them */
fn resolve_inside(root: &Dir, relative: &Path) -> Result<PathBuf, OpError> {
    let target = std::fs::canonicalize(root.path().join(relative)).map_err(|_| missing())?;
    let base = std::fs::canonicalize(root.path()).map_err(|_| missing())?;

    target
        .strip_prefix(&base)
        .map(Path::to_path_buf)
        .map_err(|_| outside())
}

fn walk_open(root: &Dir, resolved: &Path) -> Result<File, OpError> {
    let mut parts: Vec<_> = resolved
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name),
            _ => None,
        })
        .collect();
    let Some(name) = parts.pop() else {
        return Err(OpError::invalid("that path is not a regular file"));
    };
    let dir = descend_all(root, &parts, false).map_err(moved)?;

    dir.as_ref().unwrap_or(root).open_read(name).map_err(moved)
}

fn moved(error: io::Error) -> OpError {
    fs_error(error, &FILE_WORDS)
}

fn checked_regular(file: File, resolved: PathBuf) -> Result<Opened, OpError> {
    let metadata = file
        .metadata()
        .map_err(|error| OpError::Persistence(format!("cannot stat the file: {error}")))?;

    if !metadata.is_file() {
        return Err(OpError::invalid("that path is not a regular file"));
    }

    Ok(Opened {
        file,
        metadata,
        resolved,
    })
}

/* the file read is the file checked */
pub fn open_regular(root: &Path, pin: Pin, relative: &Path) -> Result<Opened, OpError> {
    let root = open_root(root, pin)?;
    let resolved = resolve_inside(&root, relative)?;
    let file = walk_open(&root, &resolved)?;

    checked_regular(file, resolved)
}

/* any link on the way is refused */
pub fn open_unlinked(root: &Path, relative: &Path) -> Result<Opened, OpError> {
    let root = open_root(root, Pin::Exact)?;
    let file = walk_open(&root, relative)?;

    checked_regular(file, relative.to_path_buf())
}
