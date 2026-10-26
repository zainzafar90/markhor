use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

use zenro_contract::folder_files::{FileExact, ReadOnlyReason};
use zenro_contract::reply::ErrorCode;

use crate::files::exact::classify;
use crate::files::open::{Pin, open_regular};
use crate::op_error::OpError;

pub const MAX_READ_BYTES: u64 = 1024 * 1024;
const MAX_PATH_BYTES: usize = 4096;
const MAX_PATH_PARTS: usize = 256;

#[derive(Debug, PartialEq, Eq)]
pub struct ReadFile {
    pub size: u64,
    pub text: String,
    pub truncated: bool,
    /* None: the bytes are not all here, so no hash vouches for them */
    pub exact: Option<FileExact>,
    /* why the content cannot be edited, before any policy switch */
    pub reason: Option<ReadOnlyReason>,
}

/* plain relative parts only; hidden files allowed */
pub fn relative_file(text: &str) -> Result<PathBuf, OpError> {
    let bad = || OpError::invalid("path must be a relative file path inside the chat folder");

    if text.is_empty() || text.len() > MAX_PATH_BYTES || text.contains('\0') {
        return Err(bad());
    }

    let mut relative = PathBuf::new();

    for component in Path::new(text).components() {
        match component {
            Component::Normal(part) => relative.push(part),
            Component::CurDir => {}
            _ => return Err(bad()),
        }
    }

    if relative.as_os_str().is_empty() || relative.components().count() > MAX_PATH_PARTS {
        return Err(bad());
    }

    Ok(relative)
}

fn has_git_part(relative: &Path) -> bool {
    relative.components().any(|part| {
        part.as_os_str()
            .as_encoded_bytes()
            .eq_ignore_ascii_case(b".git")
    })
}

pub fn read_file(root: &Path, pin: Pin, relative: &Path) -> Result<ReadFile, OpError> {
    let opened = open_regular(root, pin, relative)?;
    let mut bytes = Vec::new();

    opened
        .file
        .take(MAX_READ_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|error| OpError::Persistence(format!("cannot read the file: {error}")))?;

    if bytes.contains(&0) {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            "a binary file has no text preview",
        ));
    }

    let size = opened.metadata.len();
    let truncated = size > bytes.len() as u64;
    let linked = opened.resolved != relative;
    let path_reason = if has_git_part(relative) {
        Some(ReadOnlyReason::GitFolder)
    } else if linked {
        Some(ReadOnlyReason::Symlink)
    } else {
        (opened.metadata.nlink() > 1).then_some(ReadOnlyReason::HardLink)
    };

    if truncated {
        return Ok(ReadFile {
            size,
            truncated,
            text: String::from_utf8_lossy(&bytes).into_owned(),
            exact: None,
            reason: path_reason.or(Some(ReadOnlyReason::TooLarge)),
        });
    }

    let found = classify(&bytes);

    Ok(ReadFile {
        size,
        truncated,
        text: found.text,
        exact: Some(found.exact),
        reason: path_reason.or(found.reason),
    })
}

#[cfg(test)]
#[path = "folder-file-read-tests.rs"]
mod tests;
