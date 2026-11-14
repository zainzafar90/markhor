use std::path::{Path, PathBuf};

use markhor_contract::reply::ErrorCode;
use serde::Serialize;

use crate::files::image::image_of;
use crate::files::open::{Opened, open_unlinked};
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
        "{} is outside this chat's folder. Save or copy the real file inside the project and call show_file again.",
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
    let opened = open_unlinked(root, &relative).map_err(|error| refused_for(given, error))?;

    shown_of(opened, &relative, given)
}

#[cfg(test)]
#[path = "mcp-show-file-check-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mcp-show-file-confine-tests.rs"]
mod confine_tests;
