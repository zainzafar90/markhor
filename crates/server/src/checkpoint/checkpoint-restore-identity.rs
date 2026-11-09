use std::fs::File;
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use markhor_contract::checkpoint::{RestoreReason, RestoreState};
use sha2::{Digest, Sha256};

use crate::checkpoint::restore_files::existing;
use crate::checkpoint::restore_plan::PlanItem;
use crate::checkpoint::restore_rows::TurnRange;
use crate::files::write_facts::Kind;
use crate::git::command::ToolError;

fn file_identity(root: &Path, path: &str, range: &TurnRange) -> Result<String, ToolError> {
    let found = existing(root, range.names.os(path)).map_err(failed)?;
    let mut hash = Sha256::new();

    for part in [
        root.as_os_str().as_bytes(),
        range.names.bytes(path),
        range.target_tree.as_bytes(),
        range.last_end_tree.as_bytes(),
    ] {
        hash.update(part.len().to_le_bytes());
        hash.update(part);
    }

    let Some((at, facts)) = found else {
        hash.update(b"absent");

        return Ok(format!("{:x}", hash.finalize()));
    };

    hash.update(facts.access.to_le_bytes());

    match facts.kind {
        Kind::File => {
            hash.update(b"file");
            hash_file(&mut hash, at.dir.open_read(&at.name).map_err(failed)?).map_err(failed)?;
        }
        Kind::Symlink => {
            hash.update(b"symlink");
            hash.update(
                at.dir
                    .read_link(&at.name)
                    .map_err(failed)?
                    .as_os_str()
                    .as_bytes(),
            );
        }
        _ => hash.update(b"not-plain"),
    }

    Ok(format!("{:x}", hash.finalize()))
}

/* streamed: large files never held whole */
fn hash_file(hash: &mut Sha256, mut file: File) -> io::Result<()> {
    let mut chunk = vec![0_u8; 64 * 1024];

    loop {
        let count = file.read(&mut chunk)?;

        if count == 0 {
            return Ok(());
        }

        hash.update(&chunk[..count]);
    }
}

/* hash off the runtime; files read from disk */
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
            item.file.reason = Some(RestoreReason::Unreadable);
        }
    }
}

fn failed(error: io::Error) -> ToolError {
    ToolError::Failed(format!("cannot identify selected file: {error}"))
}
