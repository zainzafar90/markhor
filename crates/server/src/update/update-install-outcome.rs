use std::fs::File;
use std::io;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::update::attempt::clear;
use crate::update::rollback_keep::{KEPT_BINARY, KEPT_DIR, paths, restore_older};

fn digest(path: &Path) -> Result<Vec<u8>, String> {
    let mut hasher = Sha256::new();

    File::open(path)
        .and_then(|mut file| io::copy(&mut file, &mut hasher))
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;

    Ok(hasher.finalize().to_vec())
}

/* the kept copy holds this binary's bytes */
fn binary_unchanged(update_dir: &Path, exe: &Path) -> Result<bool, String> {
    let kept = update_dir.join(KEPT_DIR).join(KEPT_BINARY);

    Ok(digest(exe)? == digest(&kept)?)
}

/* otherwise both versions wait for the next start */
pub fn restore_if_unchanged(update_dir: &Path, exe: &Path) -> Result<(), String> {
    if !binary_unchanged(update_dir, exe)? {
        return Err("the installer may have replaced this binary".into());
    }

    restore_older(update_dir)?;
    clear(update_dir);

    Ok(())
}

pub fn settle_failed_launch(update_dir: &Path) {
    let restored = paths(update_dir).and_then(|(_, exe)| restore_if_unchanged(update_dir, &exe));

    if let Err(error) = restored {
        tracing::warn!(%error, "kept both saved versions; the next start settles them");
    }
}
