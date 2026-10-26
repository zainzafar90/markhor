use std::io::{self, Read};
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
                hash_file(&mut hash, &target).map_err(failed)?;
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

/* streamed, so a large file is never held whole */
fn hash_file(hash: &mut Sha256, target: &Path) -> io::Result<()> {
    let mut file = std::fs::File::open(target)?;
    let mut chunk = vec![0_u8; 64 * 1024];

    loop {
        let count = file.read(&mut chunk)?;

        if count == 0 {
            return Ok(());
        }

        hash.update(&chunk[..count]);
    }
}

/* hashes off the runtime; each file is read from disk */
pub async fn identify_all(
    root: &Path,
    mut items: Vec<PlanItem>,
    range: &TurnRange,
) -> Result<Vec<PlanItem>, ToolError> {
    let (root, range) = (root.to_path_buf(), range.clone());

    tokio::task::spawn_blocking(move || {
        items
            .iter_mut()
            .for_each(|item| identify(&root, item, &range));

        items
    })
    .await
    .map_err(|error| ToolError::Failed(format!("file identity task failed: {error}")))
}

/* one unidentifiable file must not hide the rest */
fn identify(root: &Path, item: &mut PlanItem, range: &TurnRange) {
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
