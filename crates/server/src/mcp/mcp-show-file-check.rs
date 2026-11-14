use std::path::{Path, PathBuf};

use markhor_contract::file_image::IMAGE_READ_CAP_BYTES;
use markhor_contract::reply::ErrorCode;
use serde::Serialize;

use crate::files::image::read_image;
use crate::files::open::{Pin, open_regular};
use crate::files::read::relative_file;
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

    let canonical = std::fs::canonicalize(root).ok();
    let stripped = path
        .strip_prefix(root)
        .ok()
        .or_else(|| {
            canonical
                .as_deref()
                .and_then(|real| path.strip_prefix(real).ok())
        })
        .ok_or_else(|| outside_folder(given))?;

    stripped
        .to_str()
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

/* image only if /image would serve it */
fn kind_of(root: &Path, relative: &Path, size: u64, given: &str) -> Result<ShownKind, McpFailure> {
    if size > IMAGE_READ_CAP_BYTES {
        return Ok(ShownKind::File);
    }

    match read_image(root, Pin::Trusted, relative) {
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

pub fn inspect(root: &Path, given: &str) -> Result<ShownFile, McpFailure> {
    let relative = relative_of(root, given)?;
    let opened =
        open_regular(root, Pin::Trusted, &relative).map_err(|error| refused_for(given, error))?;
    let size = opened.metadata.len();
    let kind = kind_of(root, &relative, size, given)?;
    let path = relative
        .to_str()
        .ok_or_else(|| McpFailure::refused(format!("{} is not valid text", named(given))))?;

    Ok(ShownFile {
        path: path.to_owned(),
        size,
        kind,
    })
}

#[cfg(test)]
#[path = "mcp-show-file-check-tests.rs"]
mod tests;
