use std::io;
use std::path::Path;

use markhor_contract::reply::ErrorCode;

use crate::files::exact::hash_hex;
use crate::files::read::relative_file;
use crate::files::save::Saved;
use crate::files::write_facts::Kind;
use crate::files::write_fd::Dir;
use crate::files::write_path::{FsWords, Located, fs_error, locate, locate_in, plain_parts};
use crate::files::write_remove::is_scratch_path;
use crate::op_error::OpError;

const WORDS: FsWords = FsWords {
    outside: "the path goes through a symlink or leaves the chat folder",
    missing: "no folder or file at that path",
    failed: "cannot change the folder",
};

fn exists() -> OpError {
    OpError::rejected(
        ErrorCode::PathExists,
        "a file with that name already exists",
    )
}

fn refused(why: &str) -> OpError {
    OpError::rejected(
        ErrorCode::Unsupported,
        format!("that file cannot be changed: {why}"),
    )
}

fn failed(error: io::Error) -> OpError {
    match error.kind() {
        io::ErrorKind::PermissionDenied => refused("permission denied"),
        io::ErrorKind::AlreadyExists => exists(),
        _ => fs_error(error, &WORDS),
    }
}

/* save path rules; no scratch names */
fn plain_path(text: &str) -> Result<String, OpError> {
    let relative = relative_file(text)?;
    let path = relative
        .to_str()
        .ok_or_else(|| OpError::invalid("path must be valid UTF-8"))?
        .to_owned();

    plain_parts(&path).map_err(|_| refused("it is inside .git"))?;

    if is_scratch_path(&path) {
        return Err(OpError::invalid("that name is kept for saves in progress"));
    }

    Ok(path)
}

fn check_source(at: &Located) -> Result<(), OpError> {
    let Some(facts) = at.dir.facts(&at.name).map_err(failed)? else {
        return Err(OpError::rejected(
            ErrorCode::PathNotFound,
            "no file at that path",
        ));
    };

    match facts.kind {
        Kind::File => Ok(()),
        Kind::Symlink => Err(refused("it is a symlink")),
        _ => Err(OpError::invalid("that path is not a regular file")),
    }
}

/* caller holds the folder lock */
pub fn create_file(root: &Path, path: &str) -> Result<Saved, OpError> {
    let path = plain_path(path)?;
    let at = locate(root, &path, false).map_err(failed)?;
    let file = at.dir.create_new(&at.name, 0o666).map_err(failed)?;

    file.sync_all().map_err(failed)?;
    at.dir.sync().map_err(failed)?;

    Ok(Saved {
        hash: hash_hex(&[]),
        size: 0,
    })
}

/* caller holds the folder lock */
pub fn rename_file(root: &Path, from: &str, to: &str) -> Result<(), OpError> {
    let (from, to) = (plain_path(from)?, plain_path(to)?);
    let pinned = Dir::open_pinned(root).map_err(failed)?;
    let source = locate_in(&pinned, &from, false).map_err(failed)?;
    let target = locate_in(&pinned, &to, false).map_err(failed)?;

    check_source(&source)?;
    source
        .dir
        .link_into(&source.name, &target.dir, &target.name)
        .map_err(failed)?;

    if let Err(error) = source.dir.unlink(&source.name, false) {
        return Err(undo_link(&target, error));
    }

    target.dir.sync().map_err(failed)?;
    source.dir.sync().map_err(failed)
}

/* both names exist until undone */
fn undo_link(target: &Located, error: io::Error) -> OpError {
    match target.dir.unlink(&target.name, false) {
        Ok(()) => failed(error),
        Err(cleanup) => OpError::Persistence(format!(
            "rename left both names: {error}; cleanup failed: {cleanup}"
        )),
    }
}

#[cfg(test)]
#[path = "folder-file-name-ops-tests.rs"]
mod tests;
