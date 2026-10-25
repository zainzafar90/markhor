use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use sha2::{Digest, Sha256};
use zenro_contract::checkpoint::RestoreState;

use crate::checkpoint::restore_files::safe_target;
use crate::checkpoint::restore_plan::PlanItem;
use crate::checkpoint::restore_rows::TurnRange;
use crate::git::command::ToolError;

fn file_identity(root: &Path, path: &str, range: &TurnRange) -> Result<String, ToolError> {
    let target = safe_target(root, path).map_err(failed)?;
    let mut hash = Sha256::new();

    for part in [
        root.as_os_str().as_bytes(),
        path.as_bytes(),
        range.target_tree.as_bytes(),
        range.last_end_tree.as_bytes(),
    ] {
        hash.update(part.len().to_le_bytes());
        hash.update(part);
    }

    match std::fs::symlink_metadata(&target) {
        Ok(meta) => {
            hash.update(meta.permissions().mode().to_le_bytes());

            if meta.is_file() {
                hash.update(b"file");
                hash.update(std::fs::read(&target).map_err(failed)?);
            } else if meta.file_type().is_symlink() {
                hash.update(b"symlink");
                hash.update(
                    std::fs::read_link(target)
                        .map_err(failed)?
                        .as_os_str()
                        .as_bytes(),
                );
            } else {
                hash.update(b"not-plain");
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => hash.update(b"absent"),
        Err(error) => return Err(failed(error)),
    }

    Ok(format!("{:x}", hash.finalize()))
}

/* one unidentifiable file must not hide the rest */
pub fn identify(root: &Path, item: &mut PlanItem, range: &TurnRange) {
    match file_identity(root, &item.file.path, range) {
        Ok(identity) => item.file.identity = identity,
        Err(error) => {
            tracing::warn!(%error, "restore file marked unavailable");
            item.file.state = RestoreState::Unavailable;
        }
    }
}

fn failed(error: io::Error) -> ToolError {
    ToolError::Failed(format!("cannot identify selected file: {error}"))
}
