use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Component, Path};

use zenro_contract::reply::ErrorCode;

use crate::files::write_fd::Dir;
use crate::op_error::OpError;

pub struct Located {
    pub dir: Dir,
    pub name: OsString,
}

/* what each route says for a refused, missing or failed open */
pub struct FsWords {
    pub outside: &'static str,
    pub missing: &'static str,
    pub failed: &'static str,
}

pub fn fs_error(error: io::Error, words: &FsWords) -> OpError {
    match error.kind() {
        io::ErrorKind::InvalidInput => OpError::rejected(ErrorCode::PathOutsideHome, words.outside),
        io::ErrorKind::NotFound => OpError::rejected(ErrorCode::PathNotFound, words.missing),
        _ => OpError::Persistence(format!("{}: {error}", words.failed)),
    }
}

fn refused(path: &str, why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, format!("{path} {why}"))
}

/* .git in any letter case */
pub fn is_git_name(name: &OsStr) -> bool {
    name.as_encoded_bytes().eq_ignore_ascii_case(b".git")
}

/* plain parts only; no .git in any case */
pub fn plain_parts(relative: &str) -> io::Result<Vec<&OsStr>> {
    let mut parts = Vec::new();

    for part in Path::new(relative).components() {
        let Component::Normal(name) = part else {
            return Err(refused(relative, "is not a plain relative path"));
        };

        if is_git_name(name) {
            return Err(refused(relative, "is inside .git"));
        }

        parts.push(name);
    }

    if parts.is_empty() {
        return Err(refused(relative, "is not a plain relative path"));
    }

    Ok(parts)
}

/* each folder opened from the one before; None stays at the root */
pub fn descend_all(root: &Dir, parts: &[&OsStr], create: bool) -> io::Result<Option<Dir>> {
    let mut dir: Option<Dir> = None;

    for part in parts {
        dir = Some(dir.as_ref().unwrap_or(root).descend(part, create)?);
    }

    Ok(dir)
}

pub fn locate(root: &Path, relative: &str, create_parents: bool) -> io::Result<Located> {
    let mut parts = plain_parts(relative)?;
    let Some(name) = parts.pop() else {
        return Err(refused(relative, "is not a plain relative path"));
    };
    let root = Dir::open_root(root)?;
    let inner = descend_all(&root, &parts, create_parents).map_err(|error| match error.kind() {
        io::ErrorKind::InvalidInput => refused(relative, "goes through a symlink"),
        _ => error,
    })?;

    Ok(Located {
        dir: inner.unwrap_or(root),
        name: name.to_owned(),
    })
}
