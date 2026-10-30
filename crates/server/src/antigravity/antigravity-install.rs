use std::path::{Path, PathBuf};

use tokio::sync::watch;

use crate::antigravity::error::{InstallError, Limits};
use crate::antigravity::fetch::{fetch, is_cancelled};
use crate::antigravity::layout::{current_dir, marker_path, marker_text};
use crate::antigravity::pin::Pin;
use crate::antigravity::unzip::{make_executable, unzip};

const STAGE_PREFIX: &str = ".stage-";
const OLD_PREFIX: &str = ".old-";

fn check_live(cancel: &watch::Receiver<bool>) -> Result<(), InstallError> {
    match is_cancelled(cancel) {
        true => Err(InstallError::Cancelled),
        false => Ok(()),
    }
}

/* leftovers of a crashed install; one install runs at a time */
fn sweep(root: &Path) {
    let Ok(items) = std::fs::read_dir(root) else {
        return;
    };

    for item in items.flatten() {
        let name = item.file_name().to_string_lossy().into_owned();

        if (name.starts_with(STAGE_PREFIX) || name.starts_with(OLD_PREFIX))
            && std::fs::remove_dir_all(item.path()).is_err()
        {
            tracing::warn!(
                class = "sweep-failed",
                "could not remove an old install folder"
            );
        }
    }
}

/* the old install returns if the new one cannot take its place */
fn swap_in(root: &Path, files: &Path) -> Result<(), InstallError> {
    let live = current_dir(root);
    let old = root.join(format!("{OLD_PREFIX}{}", std::process::id()));
    let had_old = live.exists();

    if had_old {
        std::fs::rename(&live, &old)?;
    }

    if let Err(error) = std::fs::rename(files, &live) {
        if had_old && std::fs::rename(&old, &live).is_err() {
            tracing::error!(
                class = "swap-restore-failed",
                "the old install was not restored"
            );
        }

        return Err(error.into());
    }

    if had_old && std::fs::remove_dir_all(&old).is_err() {
        tracing::warn!(class = "old-install-left", "an old install folder remains");
    }

    Ok(())
}

async fn stage(
    stage_dir: &Path,
    pin: &Pin,
    limits: &Limits,
    cancel: &mut watch::Receiver<bool>,
) -> Result<PathBuf, InstallError> {
    let archive = stage_dir.join("download.zip");
    let files = stage_dir.join("files");

    fetch(&pin.url, &archive, &pin.sha256, limits, cancel).await?;
    check_live(cancel)?;
    tokio::fs::create_dir(&files).await?;
    unzip(archive, files.clone(), *limits).await?;
    check_live(cancel)?;

    if !files.join(&pin.entry).is_file() {
        return Err(InstallError::Archive);
    }

    /* nothing is executable before the checksum and unpack passed */
    make_executable(&files)?;
    std::fs::write(marker_path(&files), marker_text(&pin.version, &pin.sha256))?;

    Ok(files)
}

/* an explicit action only: listing and detecting never reach here */
pub async fn install(
    root: &Path,
    pin: &Pin,
    limits: &Limits,
    mut cancel: watch::Receiver<bool>,
) -> Result<PathBuf, InstallError> {
    check_live(&cancel)?;
    tokio::fs::create_dir_all(root).await?;
    sweep(root);

    let stage_dir = root.join(format!("{STAGE_PREFIX}{}", std::process::id()));

    tokio::fs::create_dir(&stage_dir).await?;

    let outcome = match stage(&stage_dir, pin, limits, &mut cancel).await {
        Ok(files) => swap_in(root, &files),
        Err(error) => Err(error),
    };

    if std::fs::remove_dir_all(&stage_dir).is_err() && stage_dir.exists() {
        tracing::warn!(class = "stage-left", "an install staging folder remains");
    }

    outcome.map(|()| current_dir(root).join(&pin.entry))
}

#[cfg(test)]
#[path = "antigravity-install-tests.rs"]
mod tests;
