use std::collections::BTreeSet;
use std::io;
use std::path::Path;

use crate::files::write_facts::Kind;
use crate::files::write_fd::Dir;
use crate::files::write_path::plain_parts;
use crate::op_error::OpError;

pub fn flush_transferred(root: &Path, paths: &BTreeSet<&str>) -> Result<(), OpError> {
    let root = Dir::open_pinned(root).map_err(flush_error)?;

    for path in paths {
        flush_path(&root, path).map_err(flush_error)?;
    }

    root.sync().map_err(flush_error)
}

fn flush_path(root: &Dir, path: &str) -> io::Result<()> {
    let mut parts = plain_parts(path)?;
    let Some(name) = parts.pop() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "missing file name",
        ));
    };
    let mut parents = Vec::new();
    let mut present = true;

    for part in parts {
        match parents.last().unwrap_or(root).descend(part, false) {
            Ok(parent) => parents.push(parent),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                present = false;

                break;
            }
            Err(error) => return Err(error),
        }
    }

    let parent = parents.last().unwrap_or(root);

    if present
        && parent
            .facts(name)?
            .is_some_and(|facts| facts.kind == Kind::File)
    {
        let file = parent.open_read(name)?;

        if !file.metadata()?.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "file changed during move",
            ));
        }

        file.sync_all()?;
    }

    for parent in parents.iter().rev() {
        parent.sync()?;
    }

    Ok(())
}

fn flush_error(error: io::Error) -> OpError {
    OpError::Persistence(format!("worktree transfer could not be flushed: {error}"))
}
