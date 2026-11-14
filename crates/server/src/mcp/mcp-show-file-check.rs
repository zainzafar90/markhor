use std::io;
use std::path::{Path, PathBuf};

use markhor_contract::reply::ErrorCode;
use serde::Serialize;

use crate::files::image::image_of;
use crate::files::open::{Opened, Pin, open_regular};
use crate::files::read::relative_file;
use crate::files::write_fd::Dir;
use crate::mcp::failure::McpFailure;
use crate::op_error::OpError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ShownKind {
    Image,
    File,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ShownFile {
    pub path: String,
    pub size: u64,
    pub kind: ShownKind,
}

/* agent text: cut, no control characters */
fn named(given: &str) -> String {
    let clean: String = given
        .chars()
        .filter(|c| !c.is_control())
        .take(120)
        .collect();

    format!("`{clean}`")
}

fn outside_folder(given: &str) -> McpFailure {
    McpFailure::refused(format!(
        "{} is outside this chat's folder. Save it inside the project and call show_file again.",
        named(given)
    ))
}

fn inside_folder(root: &Path, given: &str) -> Result<String, McpFailure> {
    let path = Path::new(given);

    if !path.is_absolute() {
        return Ok(given.to_owned());
    }

    path.strip_prefix(root)
        .ok()
        .and_then(Path::to_str)
        .map(str::to_owned)
        .ok_or_else(|| outside_folder(given))
}

fn relative_of(root: &Path, given: &str) -> Result<PathBuf, McpFailure> {
    let inside = inside_folder(root, given)?;

    relative_file(&inside).map_err(|_| {
        McpFailure::refused(format!(
            "{} is not a plain file path inside this chat's folder (no .. parts)",
            named(given)
        ))
    })
}

fn refused_for(given: &str, error: OpError) -> McpFailure {
    match error {
        OpError::Rejected {
            code: ErrorCode::PathOutsideHome,
            ..
        } => outside_folder(given),
        OpError::Rejected { message, .. } => {
            McpFailure::refused(format!("{}: {message}", named(given)))
        }
        OpError::Persistence(detail) => {
            tracing::error!(%detail, "show_file could not read a file");

            McpFailure::Failed(format!("Markhor could not read {}", named(given)))
        }
    }
}

fn is_kind(found: &libc::stat, kind: libc::mode_t) -> bool {
    found.st_mode & libc::S_IFMT == kind
}

/* lstat each part; never follow a link */
fn through_link(root: &Path, relative: &Path) -> io::Result<bool> {
    let mut dir = Dir::open_pinned(root)?;

    for part in relative.iter() {
        let found = match dir.lstat(part) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            found => found?,
        };

        if is_kind(&found, libc::S_IFLNK) {
            return Ok(true);
        }

        if !is_kind(&found, libc::S_IFDIR) {
            return Ok(false);
        }

        dir = dir.descend(part, false)?;
    }

    Ok(false)
}

/* a dangling link must not reveal outside files */
fn missing_or_escape(root: &Path, relative: &Path, given: &str, error: OpError) -> McpFailure {
    match through_link(root, relative) {
        Ok(false) => refused_for(given, error),
        Ok(true) => outside_folder(given),
        Err(link) if link.kind() == io::ErrorKind::InvalidInput => outside_folder(given),
        Err(gone) if gone.kind() == io::ErrorKind::NotFound => refused_for(given, error),
        Err(other) => refused_for(given, OpError::Persistence(other.to_string())),
    }
}

/* image only if /image would serve it */
fn kind_of(opened: Opened, given: &str) -> Result<ShownKind, McpFailure> {
    match image_of(opened) {
        Ok(_) => Ok(ShownKind::Image),
        Err(error)
            if matches!(
                error.code(),
                ErrorCode::Unsupported | ErrorCode::FileTooLarge
            ) =>
        {
            Ok(ShownKind::File)
        }
        Err(error) => Err(refused_for(given, error)),
    }
}

fn shown_of(opened: Opened, relative: &Path, given: &str) -> Result<ShownFile, McpFailure> {
    let path = relative
        .to_str()
        .ok_or_else(|| McpFailure::refused(format!("{} is not valid text", named(given))))?;
    let size = opened.metadata.len();

    Ok(ShownFile {
        path: path.to_owned(),
        size,
        kind: kind_of(opened, given)?,
    })
}

pub fn inspect(root: &Path, given: &str) -> Result<ShownFile, McpFailure> {
    let relative = relative_of(root, given)?;
    let opened = open_regular(root, Pin::Exact, &relative).map_err(|error| match error.code() {
        ErrorCode::PathNotFound => missing_or_escape(root, &relative, given, error),
        _ => refused_for(given, error),
    })?;

    shown_of(opened, &relative, given)
}

#[cfg(test)]
#[path = "mcp-show-file-check-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mcp-show-file-confine-tests.rs"]
mod confine_tests;
