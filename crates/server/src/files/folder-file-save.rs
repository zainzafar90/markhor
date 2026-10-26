use std::io::{self, Read};
use std::path::Path;

use zenro_contract::reply::ErrorCode;

use crate::files::exact::{classify, encode, hash_hex};
use crate::files::read::{MAX_READ_BYTES, relative_file};
use crate::files::write_facts::Kind;
use crate::files::write_path::{Located, locate, plain_parts};
use crate::files::write_remove::sweep_save_scratch;
use crate::files::write_safe::{Access, Purpose, Staged};
use crate::op_error::OpError;

pub struct Save<'a> {
    pub path: &'a str,
    pub text: &'a str,
    pub expected_hash: &'a str,
    /* the user saw the conflict and chose to replace */
    pub overwrite: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Saved {
    pub hash: String,
    pub size: u64,
}

fn conflict() -> OpError {
    OpError::rejected(
        ErrorCode::FileConflict,
        "The file changed on disk since you opened it",
    )
}

fn read_only(why: &str) -> OpError {
    OpError::rejected(
        ErrorCode::Unsupported,
        format!("that file cannot be saved: {why}"),
    )
}

fn failed(error: io::Error) -> OpError {
    match error.kind() {
        io::ErrorKind::InvalidInput => OpError::rejected(
            ErrorCode::PathOutsideHome,
            "the path goes through a symlink or leaves the chat folder",
        ),
        io::ErrorKind::NotFound => {
            OpError::rejected(ErrorCode::PathNotFound, "no file at that path")
        }
        io::ErrorKind::PermissionDenied => read_only("permission denied"),
        _ => OpError::Persistence(format!("cannot save the file: {error}")),
    }
}

/* bytes now on disk; None when over the edit cap */
fn current_bytes(at: &Located) -> io::Result<Option<Vec<u8>>> {
    let mut bytes = Vec::new();

    at.dir
        .open_read(&at.name)?
        .take(MAX_READ_BYTES + 1)
        .read_to_end(&mut bytes)?;

    Ok((bytes.len() as u64 <= MAX_READ_BYTES).then_some(bytes))
}

/* the path, normalised, once the request is sound */
fn check_request(request: &Save<'_>) -> Result<String, OpError> {
    if request.text.len() as u64 > MAX_READ_BYTES {
        return Err(OpError::invalid("the text is over the 1 MiB edit limit"));
    }

    if request.expected_hash.len() != 64
        || !request
            .expected_hash
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(OpError::invalid(
            "expected_hash must be a lowercase SHA-256",
        ));
    }

    let relative = relative_file(request.path)?;
    let path = relative
        .to_str()
        .ok_or_else(|| OpError::invalid("path must be valid UTF-8"))?
        .to_owned();

    plain_parts(&path).map_err(|_| read_only("it is inside .git"))?;

    Ok(path)
}

fn check_target(at: &Located) -> Result<(), OpError> {
    let Some(facts) = at.dir.facts(&at.name).map_err(failed)? else {
        return Err(OpError::rejected(
            ErrorCode::PathNotFound,
            "no file at that path",
        ));
    };

    match facts.kind {
        Kind::File if facts.links > 1 => Err(read_only("it has other hard links")),
        Kind::File => Ok(()),
        Kind::Symlink => Err(read_only("it is a symlink")),
        _ => Err(OpError::invalid("that path is not a regular file")),
    }
}

/* the caller holds the folder lock; `before_rename` is the last moment to race */
pub fn save_file_with(
    root: &Path,
    request: &Save<'_>,
    before_rename: impl FnOnce(),
) -> Result<Saved, OpError> {
    let path = check_request(request)?;
    let at = locate(root, &path, false).map_err(failed)?;

    check_target(&at)?;
    sweep_save_scratch(&at.dir).map_err(failed)?;

    let disk = current_bytes(&at).map_err(failed)?;
    let disk_hash = disk.as_deref().map(hash_hex);
    let matches = disk_hash.as_deref() == Some(request.expected_hash);

    if !matches && !request.overwrite {
        return Err(conflict());
    }

    let convention = disk.as_deref().map(|bytes| classify(bytes).exact);
    let bytes = match &convention {
        Some(exact) => encode(request.text, exact),
        None => request.text.as_bytes().to_vec(),
    };
    let access = Access {
        exact: None,
        created: 0o666,
    };
    let staged = Staged::file(&at, &bytes, Purpose::Save, access).map_err(failed)?;

    before_rename();

    if !request.overwrite && current_hash(&at).map_err(failed)? != disk_hash {
        staged.discard().map_err(failed)?;

        return Err(conflict());
    }

    staged.commit().map_err(failed)?;

    Ok(Saved {
        hash: hash_hex(&bytes),
        size: bytes.len() as u64,
    })
}

fn current_hash(at: &Located) -> io::Result<Option<String>> {
    Ok(current_bytes(at)?.map(|bytes| hash_hex(&bytes)))
}

pub fn save_file(root: &Path, request: &Save<'_>) -> Result<Saved, OpError> {
    save_file_with(root, request, || {})
}

#[cfg(test)]
#[path = "folder-file-save-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "folder-file-save-refusal-tests.rs"]
mod refusal_tests;

#[cfg(test)]
#[path = "folder-file-save-crash-tests.rs"]
mod crash_tests;
