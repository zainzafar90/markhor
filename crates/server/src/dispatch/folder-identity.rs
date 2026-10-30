use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use markhor_contract::reply::ErrorCode;

use crate::op_error::OpError;

/* siblings share head and index; linked worktrees differ */
pub fn folder_identity(folder: &Path) -> Result<PathBuf, OpError> {
    let mut ancestor = folder;
    let mut missing = Vec::new();
    let mut canonical = loop {
        match std::fs::canonicalize(ancestor) {
            Ok(path) => break path,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                let Some(name) = ancestor.file_name() else {
                    return Err(unreadable(error));
                };

                missing.push(name);
                ancestor = ancestor.parent().ok_or_else(|| unreadable(error))?;
            }
            Err(error) => return Err(unreadable(error)),
        }
    };

    for name in missing.into_iter().rev() {
        canonical.push(name);
    }

    for root in canonical.ancestors() {
        match std::fs::metadata(root.join(".git")) {
            Ok(_) => return Ok(root.to_path_buf()),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(unreadable(error)),
        }
    }

    Ok(canonical)
}

fn unreadable(error: std::io::Error) -> OpError {
    OpError::rejected(
        ErrorCode::GitFailed,
        format!("cannot identify the work folder: {error}"),
    )
}
