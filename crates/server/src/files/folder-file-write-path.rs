use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Component, Path};

use markhor_contract::reply::ErrorCode;

use crate::files::write_fd::Dir;
use crate::op_error::OpError;

pub struct Located {
    pub dir: Dir,
    pub name: OsString,
}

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

fn refused(path: &OsStr, why: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("{} {why}", path.to_string_lossy()),
    )
}

/* .git in any letter case */
pub fn is_git_name(name: &OsStr) -> bool {
    name.as_encoded_bytes().eq_ignore_ascii_case(b".git")
}

/* plain parts only; no .git in any case */
pub fn plain_parts<R: AsRef<OsStr> + ?Sized>(relative: &R) -> io::Result<Vec<&OsStr>> {
    let relative = relative.as_ref();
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

/* None: stay at the root */
pub fn descend_all(root: &Dir, parts: &[&OsStr], create: bool) -> io::Result<Option<Dir>> {
    let mut dir: Option<Dir> = None;

    for part in parts {
        dir = Some(dir.as_ref().unwrap_or(root).descend(part, create)?);
    }

    Ok(dir)
}

pub fn duplicate(dir: &Dir) -> io::Result<Dir> {
    Ok(Dir {
        fd: dir.fd.try_clone()?,
        path: dir.path.clone(),
    })
}

/* persisted roots are canonical; links are refused */
pub fn locate<R: AsRef<OsStr> + ?Sized>(
    root: &Path,
    relative: &R,
    create_parents: bool,
) -> io::Result<Located> {
    locate_in(&Dir::open_pinned(root)?, relative, create_parents)
}

fn is_inside_dot_git(root: &Dir) -> bool {
    root.path()
        .components()
        .any(|part| matches!(part, Component::Normal(name) if is_git_name(name)))
}

pub fn locate_in<R: AsRef<OsStr> + ?Sized>(
    root: &Dir,
    relative: &R,
    create_parents: bool,
) -> io::Result<Located> {
    let relative = relative.as_ref();

    if is_inside_dot_git(root) {
        return Err(refused(relative, "is under a root inside .git"));
    }

    let mut parts = plain_parts(relative)?;
    let Some(name) = parts.pop() else {
        return Err(refused(relative, "is not a plain relative path"));
    };
    let inner = descend_all(root, &parts, create_parents).map_err(|error| match error.kind() {
        io::ErrorKind::InvalidInput => refused(relative, "goes through a symlink"),
        _ => error,
    })?;

    Ok(Located {
        dir: match inner {
            Some(inner) => inner,
            None => duplicate(root)?,
        },
        name: name.to_owned(),
    })
}
