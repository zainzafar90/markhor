use std::fs::{File, Metadata};
use std::io;
use std::path::{Component, Path, PathBuf};

use zenro_contract::reply::ErrorCode;

use crate::files::write_fd::Dir;
use crate::op_error::OpError;

/* a reference folder must still be exactly where it was listed */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pin {
    Trusted,
    Exact,
}

pub struct Opened {
    pub file: File,
    /* from the opened descriptor, not from a path */
    pub metadata: Metadata,
    /* where the bytes really came from, inside the root */
    pub resolved: PathBuf,
}

fn missing() -> OpError {
    OpError::rejected(ErrorCode::PathNotFound, "no file at that path")
}

fn outside() -> OpError {
    OpError::rejected(
        ErrorCode::PathOutsideHome,
        "the file resolves outside the chat folder",
    )
}

fn open_root(root: &Path, pin: Pin) -> Result<Dir, OpError> {
    let opened = match pin {
        Pin::Trusted => Dir::open_root(root),
        Pin::Exact => Dir::open_pinned(root),
    };

    opened.map_err(|error| match error.kind() {
        io::ErrorKind::InvalidInput => outside(),
        io::ErrorKind::NotFound => {
            OpError::rejected(ErrorCode::PathNotFound, "the reference folder is gone")
        }
        _ => OpError::Persistence(format!("cannot open the folder: {error}")),
    })
}

/* links inside the root are followed once, then the target is re-walked without them */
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
    let mut dir: Option<Dir> = None;

    for part in parts {
        let next = dir.as_ref().unwrap_or(root).descend(part, false);

        dir = Some(next.map_err(moved)?);
    }

    dir.as_ref().unwrap_or(root).open_read(name).map_err(moved)
}

fn moved(error: io::Error) -> OpError {
    match error.kind() {
        io::ErrorKind::InvalidInput => outside(),
        io::ErrorKind::NotFound => missing(),
        _ => OpError::Persistence(format!("cannot open the file: {error}")),
    }
}

/* the file read is the file checked: opened by descriptor, then fstat */
pub fn open_regular(root: &Path, pin: Pin, relative: &Path) -> Result<Opened, OpError> {
    let root = open_root(root, pin)?;
    let resolved = resolve_inside(&root, relative)?;
    let file = walk_open(&root, &resolved)?;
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
