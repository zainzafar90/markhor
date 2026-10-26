use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Component, Path};

use crate::files::write_fd::Dir;

/* a folder held open, and the one name inside it */
pub struct Located {
    pub dir: Dir,
    pub name: OsString,
}

fn refused(path: &str, why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, format!("{path} {why}"))
}

/* plain parts only; no .git in any case */
pub fn plain_parts(relative: &str) -> io::Result<Vec<&OsStr>> {
    let mut parts = Vec::new();

    for part in Path::new(relative).components() {
        let Component::Normal(name) = part else {
            return Err(refused(relative, "is not a plain relative path"));
        };

        if name.as_encoded_bytes().eq_ignore_ascii_case(b".git") {
            return Err(refused(relative, "is inside .git"));
        }

        parts.push(name);
    }

    if parts.is_empty() {
        return Err(refused(relative, "is not a plain relative path"));
    }

    Ok(parts)
}

/* each folder opened from the one before, never through a link */
pub fn locate(root: &Path, relative: &str, create_parents: bool) -> io::Result<Located> {
    let mut parts = plain_parts(relative)?;
    let Some(name) = parts.pop() else {
        return Err(refused(relative, "is not a plain relative path"));
    };
    let mut dir = Dir::open_root(root)?;

    for part in parts {
        dir = dir
            .descend(part, create_parents)
            .map_err(|error| match error.kind() {
                io::ErrorKind::InvalidInput => refused(relative, "goes through a symlink"),
                _ => error,
            })?;
    }

    Ok(Located {
        dir,
        name: name.to_owned(),
    })
}
