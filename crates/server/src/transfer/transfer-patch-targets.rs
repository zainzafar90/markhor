use std::path::{Component, Path, PathBuf};

use crate::op_error::OpError;
use crate::transfer::patch_check::MAX_OUTPUT_BYTES;
use crate::transfer::refusal::refused;

/* git grows existing files and follows links; check */
pub fn check_targets(worktree: &Path, paths: &[PathBuf], fixed: u64) -> Result<(), OpError> {
    let mut total = fixed;

    for path in paths {
        let relative = Path::new(path);

        if relative.is_absolute()
            || relative
                .components()
                .any(|part| part == Component::ParentDir)
        {
            return Err(refused("The patch path is outside the worktree"));
        }

        let found = match std::fs::symlink_metadata(worktree.join(relative)) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(refused(&format!("Cannot check a patch target: {error}"))),
        };

        if found.file_type().is_symlink() {
            return Err(refused(
                "The uncommitted changes edit a link, which a move does not carry",
            ));
        }

        total = total.saturating_add(found.len());
    }

    match total > MAX_OUTPUT_BYTES {
        true => Err(refused("The uncommitted changes would write over 200 MiB")),
        false => Ok(()),
    }
}
